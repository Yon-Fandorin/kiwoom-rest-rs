#!/usr/bin/env python3
"""공개 가이드의 메뉴와 계약 표만 비공개 관찰 자료로 수집"""
import argparse
import datetime as dt
import hashlib
import inspect
from html.parser import HTMLParser
from http.client import HTTPException
import json
from pathlib import Path
import re
import sys
import time
import urllib.parse
import urllib.request

SKILL = Path(__file__).resolve().parents[1]
INVENTORY = SKILL.parents[2] / 'crates/kiwoom-domain/api-inventory.json'
BASELINE = SKILL / 'api-guide-baseline.json'
MENU_URL = 'https://openapi.kiwoom.com/m/guide/apiguide?dummyVal=0'
GUIDE_ROOT = 'https://openapi.kiwoom.com/m/guide/apiguide'
CALL = re.compile(r"goToGuide\(\s*['\"]([A-Za-z0-9]+)['\"]\s*,\s*['\"]([A-Za-z0-9]+)['\"]\s*\)")
MAX_BYTES = 8 * 1024 * 1024
FORMAT = 1


def public_url(url):
    """공개 문서 경로 밖으로 나가는 요청과 리다이렉트 차단"""
    parsed = urllib.parse.urlsplit(url)
    allowed_path = re.fullmatch(r'/m/guide/apiguide(?:/[A-Za-z0-9]+/[A-Za-z0-9]+)?', parsed.path)
    if (parsed.scheme != 'https' or parsed.netloc != 'openapi.kiwoom.com'
            or not allowed_path or parsed.fragment
            or parsed.query not in ('', 'dummyVal=0')):
        raise ValueError('Only public mobile guide URLs are allowed')
    return url


class GuideRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        public_url(newurl)
        return super().redirect_request(req, fp, code, msg, headers, newurl)


def fetch(url):
    request = urllib.request.Request(public_url(url), headers={'User-Agent': 'IndependentGuideObserver/1.0'})
    with urllib.request.build_opener(GuideRedirect()).open(request, timeout=20) as response:
        public_url(response.url)
        data = response.read(MAX_BYTES + 1)
        if len(data) > MAX_BYTES:
            raise ValueError('Public guide exceeds response bound')
        length = response.headers.get('Content-Length')
        if length is not None and len(data) < int(length):
            raise ValueError('Public guide response shorter than Content-Length')
        return data.decode('utf-8')


def menu_routes(html):
    routes = {}
    for group, api_id in CALL.findall(html):
        if api_id in routes and routes[api_id] != group:
            raise ValueError(f'Conflicting guide routes for {api_id}')
        routes[api_id] = group
    if not routes:
        raise ValueError('No public API IDs extracted; review the parser')
    return dict(sorted(routes.items()))


def normalized(text):
    return ' '.join(text.split())


class Tables(HTMLParser):
    """표의 식별 정보와 셀 경계를 보존하고 HTML과 코드 예제는 제외"""
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.tables = []
        self.table = None
        self.row = None
        self.cell = None
        self.caption = None
        self.ignored = 0
        self.active_routes = set()
        self.li_depth = 0
        self.active_depth = None
        self.active_item_routes = set()
        self.active_span = None

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if tag == 'li':
            self.li_depth += 1
            if 'active' in attrs.get('class', '').split():
                self.active_depth = self.li_depth
                self.active_item_routes = set(CALL.findall(attrs.get('onclick', '')))
        if tag == 'span' and self.active_depth is not None:
            self.active_span = []
        if tag in ('script', 'style', 'pre', 'code'):
            self.ignored += 1
        if self.ignored:
            return
        if tag == 'table':
            if self.table is not None:
                raise ValueError('Nested contract tables need parser review')
            self.table = {'caption': '', 'rows': []}
        elif self.table is not None:
            if tag == 'caption':
                self.caption = []
            elif tag == 'tr':
                self.row = []
            elif tag in ('td', 'th'):
                self.cell = {'text': [], 'kind': tag,
                             'rowspan': attrs.get('rowspan', '1'),
                             'colspan': attrs.get('colspan', '1')}
            elif tag == 'br':
                self.handle_data(' ')

    def handle_data(self, data):
        if self.ignored:
            return
        if self.active_span is not None:
            self.active_span.append(data)
        if self.caption is not None:
            self.caption.append(data)
        if self.cell is not None:
            self.cell['text'].append(data)

    def handle_endtag(self, tag):
        if tag == 'span' and self.active_span is not None:
            visible_id = normalized(''.join(self.active_span))
            for group, api_id in self.active_item_routes:
                if visible_id == api_id:
                    self.active_routes.add((group, api_id))
            self.active_span = None
        if tag == 'li':
            if self.li_depth == self.active_depth:
                self.active_depth = None
                self.active_item_routes = set()
                self.active_span = None
            self.li_depth = max(0, self.li_depth - 1)
        if tag in ('script', 'style', 'pre', 'code'):
            self.ignored = max(0, self.ignored - 1)
            return
        if self.ignored or self.table is None:
            return
        if tag == 'caption' and self.caption is not None:
            self.table['caption'] = normalized(''.join(self.caption))
            self.caption = None
        elif tag in ('td', 'th') and self.cell is not None:
            if self.row is None:
                raise ValueError('Contract cell without row')
            self.cell['text'] = normalized(''.join(self.cell['text']))
            self.row.append(self.cell)
            self.cell = None
        elif tag == 'tr' and self.row is not None:
            self.table['rows'].append(self.row)
            self.row = None
        elif tag == 'table':
            self.tables.append(self.table)
            self.table = None


def contract_tables(html, api_id, *, group):
    parser = Tables()
    parser.feed(html)
    parser.close()
    if parser.active_routes != {(group, api_id)}:
        raise ValueError(f'Selected guide route is not {group}/{api_id}')
    tables = [table for table in parser.tables if table['caption']]
    validate_tables(tables)
    return tables


def validate_tables(tables):
    has_route = False
    sides = set()
    for table in tables:
        route = set()
        has_content = False
        for row in table['rows']:
            if any(cell['text'].strip() for cell in row):
                has_content = True
            if row and row[0]['text'] in {'Method', 'URL'}:
                if len(row) < 2 or not row[1]['text'].strip():
                    raise ValueError('Missing basic Method/URL value')
                route.add(row[0]['text'])
        if route == {'Method', 'URL'}:
            has_route = True

        caption = table['caption']
        if '요청' in caption and '응답' in caption:
            raise ValueError('Mixed request/response contract table caption')
        side = re.match(r'^(요청|응답)\s+(?:Body|Header)\b', caption)
        if side:
            if not has_content:
                raise ValueError('Empty request/response contract table')
            sides.add(side[1])

    if not has_route:
        raise ValueError('Missing basic Method/URL contract table')
    if sides != {'요청', '응답'}:
        raise ValueError('Missing distinct request/response contract tables')


def digest(value):
    data = json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(',', ':')).encode()
    return hashlib.sha256(data).hexdigest()


def parser_fingerprint():
    # 수집 명령이나 비교 보고서가 바뀌어도 같은 메뉴와 표를 비교할 수 있도록 파싱 코드만 포함
    parts = (menu_routes, normalized, Tables, contract_tables, validate_tables, digest)
    return digest([CALL.pattern, CALL.flags, *(inspect.getsource(part) for part in parts)])


def observation_error(error):
    if isinstance(error, HTTPException):
        return f'HTTP response failed ({type(error).__name__})'
    return str(error)


def validate_routes(routes):
    for api_id, group in routes.items():
        if not isinstance(api_id, str) or not isinstance(group, str):
            raise ValueError('Guide IDs and groups must be strings')


def capture(args):
    if bool(args.menu_file) != bool(args.detail_dir):
        raise ValueError('Offline mode requires both --menu-file and --detail-dir')
    if args.out.exists():
        raise ValueError('Choose a new snapshot directory; never overwrite a baseline')
    if args.ids is not None and not args.ids.strip():
        raise ValueError('Explicit --ids must not be empty')

    inventory = json.loads(args.inventory.read_text())
    if not isinstance(inventory, dict) or not isinstance(inventory.get('entries'), list):
        raise ValueError('Expected an inventory with an entries array')
    local_routes = {entry['id']: entry['public_guide_group'] for entry in inventory['entries']}
    validate_routes(local_routes)
    if len(local_routes) != len(inventory['entries']):
        raise ValueError('Duplicate IDs in local inventory')

    menu = args.menu_file.read_text() if args.menu_file else fetch(MENU_URL)
    routes = menu_routes(menu)
    requested = sorted(set(args.ids.split(','))) if args.ids is not None else sorted(routes)
    if not requested or any(api_id not in routes for api_id in requested):
        raise ValueError('Requested IDs must occur in the fresh guide menu')
    snapshot = {'format': FORMAT, 'parser': parser_fingerprint(),
                'observed_at': dt.datetime.now(dt.timezone.utc).isoformat(),
                'source': MENU_URL, 'acquisition': 'offline_fixture' if args.menu_file else 'public_https',
                'scope': 'all_listed' if args.ids is None else 'subset',
                'routes': routes, 'requested_ids': requested, 'pages': {}, 'errors': {},
                'inventory_difference': {
                    'added': sorted(routes.keys() - local_routes.keys()),
                    'removed': sorted(local_routes.keys() - routes.keys()),
                    'rerouted': sorted(api_id for api_id in routes.keys() & local_routes.keys()
                                       if routes[api_id] != local_routes[api_id])}}
    args.out.mkdir(parents=True)
    for api_id in requested:
        url = public_url(f'{GUIDE_ROOT}/{routes[api_id]}/{api_id}')
        try:
            if args.detail_dir:
                html = (args.detail_dir / f'{api_id}.html').read_text()
            else:
                time.sleep(args.interval)
                html = fetch(url)
            tables = contract_tables(html, api_id, group=routes[api_id])
            snapshot['pages'][api_id] = {'source': url, 'sha256': digest(tables), 'tables': tables}
        except (OSError, ValueError, HTTPException) as error:
            message = observation_error(error)
            snapshot['errors'][api_id] = message
            if isinstance(error, HTTPException):
                print(f'Observation failed for {api_id}: {message}', file=sys.stderr)
    (args.out / 'snapshot.json').write_text(json.dumps(snapshot, ensure_ascii=False, indent=2) + '\n')
    return 2 if snapshot['errors'] else 0


def validate_snapshot(snapshot):
    if (not isinstance(snapshot, dict) or snapshot.get('format') != FORMAT
            or not isinstance(snapshot.get('parser'), str) or not snapshot['parser']
            or not isinstance(snapshot.get('observed_at'), str)):
        raise ValueError('Unsupported snapshot format')
    routes = snapshot['routes']
    requested = snapshot['requested_ids']
    if (not isinstance(routes, dict) or not isinstance(requested, list)
            or not isinstance(snapshot['pages'], dict) or not isinstance(snapshot['errors'], dict)):
        raise ValueError('Invalid snapshot collection types')
    validate_routes(routes)
    if not routes or not requested or len(requested) != len(set(requested)):
        raise ValueError('Empty or duplicate snapshot scope')
    if not set(requested).issubset(routes):
        raise ValueError('Requested IDs outside snapshot menu')
    if snapshot['scope'] not in ('all_listed', 'subset'):
        raise ValueError('Unknown snapshot scope')
    if snapshot['scope'] == 'all_listed' and set(requested) != set(routes):
        raise ValueError('Whole-catalog scope omits menu IDs')
    if set(snapshot['pages']) | set(snapshot['errors']) != set(requested):
        raise ValueError('Snapshot page coverage is inconsistent')
    if set(snapshot['pages']) & set(snapshot['errors']):
        raise ValueError('Successful and failed page sets overlap')
    for api_id, page in snapshot['pages'].items():
        if page['sha256'] != digest(page['tables']):
            raise ValueError(f'Table fingerprint mismatch for {api_id}')
        validate_snapshot_tables(page['tables'])
        if page['source'] != public_url(f'{GUIDE_ROOT}/{routes[api_id]}/{api_id}'):
            raise ValueError('Snapshot source/route mismatch')


def validate_snapshot_tables(tables):
    if not isinstance(tables, list):
        raise ValueError('Expected a snapshot table array')
    for table in tables:
        if not isinstance(table['caption'], str) or not isinstance(table['rows'], list):
            raise ValueError('Invalid snapshot table')
        for row in table['rows']:
            if not isinstance(row, list) or any(not isinstance(cell['text'], str) for cell in row):
                raise ValueError('Invalid snapshot row or cell text')
    validate_tables(tables)


def make_baseline(snapshot):
    validate_snapshot(snapshot)
    if snapshot.get('acquisition') != 'public_https':
        raise ValueError('A baseline requires a public HTTPS capture')
    if snapshot['scope'] != 'all_listed' or snapshot['errors']:
        raise ValueError('A baseline requires a complete guide capture')
    pages = {api_id: {'group': group, 'sha256': snapshot['pages'][api_id]['sha256']}
             for api_id, group in sorted(snapshot['routes'].items())}
    baseline = {'observed_at': snapshot['observed_at'], 'parser': snapshot['parser'], 'pages': pages}
    validate_baseline(baseline)
    return baseline


def validate_baseline(baseline):
    if not isinstance(baseline, dict) or set(baseline) != {'observed_at', 'parser', 'pages'}:
        raise ValueError('Unsupported baseline format')
    pages = baseline['pages']
    if not isinstance(pages, dict) or not pages or not re.fullmatch('[0-9a-f]{64}', baseline['parser']):
        raise ValueError('Missing pages or invalid parser fingerprint')
    if dt.datetime.fromisoformat(baseline['observed_at']).tzinfo is None:
        raise ValueError('Missing baseline time zone')
    for api_id, page in pages.items():
        if (not isinstance(page, dict) or set(page) != {'group', 'sha256'}
                or not re.fullmatch('[A-Za-z0-9]+', api_id)
                or not re.fullmatch('[A-Za-z0-9]+', page['group'])
                or not re.fullmatch('[0-9a-f]{64}', page['sha256'])):
            raise ValueError(f'Invalid baseline page for {api_id}')


def compare(before, after, *, baseline=False):
    if baseline:
        validate_baseline(before)
        routes = {api_id: page['group'] for api_id, page in before['pages'].items()}
        before = dict(before, routes=routes, scope='all_listed', errors={})
    else:
        validate_snapshot(before)
    validate_snapshot(after)
    old = set(before['routes'])
    new = set(after['routes'])
    reasons = []
    if before['parser'] != after['parser']:
        reasons.append('parser_changed')
    if before['scope'] != after['scope'] or (before['scope'] == 'subset'
            and set(before['requested_ids']) != set(after['requested_ids'])):
        reasons.append('scope_changed')
    if before['errors'] or after['errors']:
        reasons.append('failed_pages')
    common_pages = before['pages'].keys() & after['pages'].keys()
    changed = sorted(api_id for api_id in common_pages
                     if before['pages'][api_id]['sha256'] != after['pages'][api_id]['sha256'])
    result = {'before_observed_at': before['observed_at'], 'after_observed_at': after['observed_at'],
              'coverage': {'before_scope': before['scope'], 'after_scope': after['scope'],
                           'before_failed': before['errors'], 'after_failed': after['errors'],
                           'incomparable_reasons': reasons,
                           'not_table_compared': sorted((old | new) - set(common_pages)),
                           'excluded': ['prose_outside_tables', 'samples', 'notices', 'live_broker_behavior']},
              'added': sorted(new - old), 'removed_candidates': sorted(old - new),
              'rerouted': sorted(api_id for api_id in old & new if before['routes'][api_id] != after['routes'][api_id]),
              'table_changed': changed}
    if not baseline:
        result['table_diffs'] = {
            api_id: {'before': before['pages'][api_id]['tables'], 'after': after['pages'][api_id]['tables']}
            for api_id in changed
        }
    if reasons:
        result['status'] = 'incomplete'
    elif any(result[key] for key in ('added', 'removed_candidates', 'rerouted', 'table_changed')):
        result['status'] = 'changed'
    else:
        result['status'] = 'unchanged_extracted_scope'
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    cap = commands.add_parser('capture')
    cap.add_argument('--inventory', type=Path, default=INVENTORY, help='기본값은 도메인 크레이트의 API 목록')
    cap.add_argument('--out', type=Path, required=True)
    cap.add_argument('--ids')
    cap.add_argument('--menu-file', type=Path)
    cap.add_argument('--detail-dir', type=Path)
    cap.add_argument('--interval', type=float, default=0.5)
    baseline = commands.add_parser('baseline')
    baseline.add_argument('--snapshot', type=Path, required=True)
    baseline.add_argument('--out', type=Path, required=True)
    diff = commands.add_parser('diff')
    source = diff.add_mutually_exclusive_group()
    source.add_argument('--before', type=Path)
    source.add_argument('--baseline', type=Path, default=BASELINE, help='기본값은 스킬에 포함된 기준 지문')
    diff.add_argument('--after', type=Path, required=True)
    diff.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    try:
        if args.command == 'capture':
            if args.interval < 0.5:
                raise ValueError('Minimum request interval is 0.5 seconds')
            return capture(args)
        if args.out.exists():
            raise ValueError('Choose a new output path')
        if args.command == 'baseline':
            result = make_baseline(json.loads(args.snapshot.read_text()))
        else:
            before = json.loads((args.before or args.baseline).read_text())
            after = json.loads(args.after.read_text())
            result = compare(before, after, baseline=args.before is None)
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(json.dumps(result, ensure_ascii=False, indent=2) + '\n')
        if args.command == 'baseline':
            return 0
        return {'incomplete': 2, 'changed': 1, 'unchanged_extracted_scope': 0}[result['status']]
    except (OSError, ValueError, KeyError, TypeError, HTTPException) as error:
        print(f'Observation failed: {observation_error(error)}', file=sys.stderr)
        return 2


if __name__ == '__main__':
    sys.exit(main())
