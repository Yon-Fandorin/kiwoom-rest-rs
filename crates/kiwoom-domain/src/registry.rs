//! 독립적으로 작성한 구체적 계약만 전송 경로 집합에 포함

mod accounts;
mod analytics;
mod charts;
mod limits;
mod market;
mod orders;
mod products;

pub use limits::{CallLimit, published_limits};

const CORE_CONTRACTS: &[(&str, &str)] =
    &[("au10001", "/oauth2/token"), ("au10002", "/oauth2/revoke")];

fn http_contracts() -> impl Iterator<Item = (&'static str, &'static str)> {
    CORE_CONTRACTS
        .iter()
        .copied()
        .chain(accounts::CONTRACTS.iter().copied())
        .chain(market::CONTRACTS.iter().copied())
        .chain(charts::CONTRACTS.iter().copied())
        .chain(analytics::CONTRACTS.iter().copied())
        .chain(products::CONTRACTS.iter().copied())
        .chain(orders::READ_CONTRACTS.iter().copied())
        .chain(orders::WRITE_CONTRACTS.iter().copied())
}

/// 독립 HTTP 계약에 API-ID와 경로가 정확히 일치하는 쌍이 등록되어 있는지 확인
pub fn implemented_pair(id: &str, path: &str) -> bool {
    http_contracts().any(|pair| pair == (id, path))
}

/// HTTP 계약 식별자의 등록 여부 확인
/// WebSocket 피드·RPC는 제외
pub fn implemented_id(id: &str) -> bool {
    http_contracts().any(|(api, _)| api == id)
}

/// 등록된 HTTP 계약이 OAuth와 금융 변경을 제외한 조회인지 확인
pub fn read_only_pair(id: &str, path: &str) -> bool {
    !id.starts_with("au") && !financial_write_pair(id, path) && implemented_pair(id, path)
}

/// HTTP 계약이 금융 변경에 해당하는지 확인
/// 실행 허용 여부는 판단하지 않음
pub fn financial_write_pair(id: &str, path: &str) -> bool {
    orders::WRITE_CONTRACTS.contains(&(id, path))
}

#[cfg(test)]
mod tests;
