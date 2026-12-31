use std::{
    net::{TcpListener, TcpStream as ServerStream},
    thread::{self, JoinHandle},
};

use kelson_websocket::{
    WebSocket,
    tungstenite::{
        self, Message,
        protocol::frame::{
            Frame,
            coding::{Data, OpCode},
        },
    },
};
use kiwoom_core::Secret;
use kiwoom_domain::ws::conditions::Ka10171Request;
use rustls::crypto::CryptoProvider;
use tokio::{io::AsyncReadExt, net::TcpListener as AsyncTcpListener};

use super::*;
use crate::runtime::{
    tls::tests::{OTHER_SERVER, SERVER, tls_acceptor, trusted},
    ws::session::{SessionOptions, WsSession},
};

const LOGIN_REPLY: &str = "{\"trnm\":\"LOGIN\",\"return_code\":0}";

// 한 WebSocket 연결을 별도 스레드에서 처리하는 loopback 서버
fn serve<T: Send + 'static>(
    handler: impl FnOnce(tungstenite::WebSocket<ServerStream>) -> T + Send + 'static,
) -> (String, JoinHandle<T>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        // 클라이언트가 잘못 동작해도 서버 스레드가 끝나도록 제한
        let limit = Some(Duration::from_secs(5));
        stream.set_read_timeout(limit).unwrap();
        stream.set_write_timeout(limit).unwrap();
        handler(tungstenite::accept(stream).unwrap())
    });
    (url, server)
}

async fn connect(url: &str, max: usize) -> WebSocketTransport {
    WebSocketTransport::connect(url, max, Duration::from_secs(2))
        .await
        .unwrap()
}

// 명시적으로 연 로컬 연결에서 LOGIN 텍스트 교환
// 미지원 서비스는 전송 전에 거부
#[tokio::test]
async fn local_websocket_mock_connects_and_exchanges_frames() {
    // 공백, 줄바꿈과 숫자 표기를 바꾸지 않는지 확인하는 원문
    const RAW: &str = "{ \"trnm\" : \"REAL\",\n\"price\":\"-0001.50\", \"n\":1.50e3, \
                       \"name\":\"\\uc0bc 성\" }";
    let (url, server) = serve(|mut ws| {
        let text = ws.read().unwrap().into_text().unwrap();
        let v: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["trnm"], "LOGIN");
        assert_eq!(v["token"], "synthetic");
        ws.send(Message::Text(LOGIN_REPLY.into())).unwrap();
        ws.send(Message::Text(RAW.into())).unwrap();
        // 종료 프레임에 대한 응답까지 처리
        while ws.read().is_ok() {}
    });
    let mut transport = connect(&url, 1024).await;
    assert!(matches!(
        transport.send("{\"trnm\":\"ORDER\"}".into()).await,
        Err(ClientError::UnsupportedApi)
    ));
    transport
        .send("{\"trnm\":\"LOGIN\",\"token\":\"synthetic\"}".into())
        .await
        .unwrap();
    assert_eq!(transport.receive().await.unwrap(), LOGIN_REPLY);
    assert_eq!(transport.receive().await.unwrap(), RAW);
    // 연결 주소와 메시지를 Debug에 남기지 않음
    assert_eq!(format!("{transport:?}"), "WebSocketTransport { .. }");
    transport.close().await.unwrap();
    // 닫은 연결의 송수신과 재종료는 전송 실패
    assert!(matches!(
        transport.receive().await,
        Err(ClientError::Transport)
    ));
    assert!(matches!(
        transport.send("{\"trnm\":\"PING\"}".into()).await,
        Err(ClientError::Transport)
    ));
    assert!(matches!(
        transport.close().await,
        Err(ClientError::Transport)
    ));
    server.join().unwrap();
}

// 0이거나 시계에 더할 수 없는 한도는 연결 시도 전에 거부하며 팩토리에도 같은 한도 적용
#[tokio::test]
async fn unusable_connection_limits_are_rejected_before_network() {
    for (bytes, timeout) in [
        (1024, Duration::MAX),
        (1024, Duration::ZERO),
        (0, Duration::from_secs(2)),
    ] {
        assert!(
            matches!(
                WebSocketFactory::with_explicit_network_opt_in(
                    Environment::Sandbox,
                    bytes,
                    timeout
                ),
                Err(ClientError::InvalidRequest(_))
            ),
            "{bytes} {timeout:?}"
        );
        assert!(
            matches!(
                WebSocketTransport::connect("ws://127.0.0.1:0", bytes, timeout).await,
                Err(ClientError::InvalidRequest(_))
            ),
            "{bytes} {timeout:?}"
        );
    }
}

// 업그레이드나 TLS 협상에 응답하지 않는 서버는 연결 전체 기한에서 종료
#[tokio::test]
async fn connect_deadline_covers_tls_and_upgrade() {
    for scheme in ["ws", "wss"] {
        // accept하지 않아도 운영체제가 TCP 연결을 받아 두고 응답은 보내지 않음
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("{scheme}://{}", listener.local_addr().unwrap());
        let timeout = Duration::from_millis(200);
        let started = Instant::now();
        let result = time::timeout(
            Duration::from_secs(5),
            WebSocketTransport::connect(&url, 1024, timeout),
        )
        .await;
        assert!(
            matches!(result, Ok(Err(ClientError::Transport))),
            "{scheme}: {result:?}"
        );
        assert!(started.elapsed() >= timeout, "{scheme}");
    }
}

// wss 주소는 평문 업그레이드 대신 호스트 이름을 담은 TLS ClientHello로 시작
#[tokio::test]
async fn secure_url_starts_tls_for_the_host_name() {
    let listener = AsyncTcpListener::bind(("localhost", 0)).await.unwrap();
    let url = format!("wss://localhost:{}", listener.local_addr().unwrap().port());
    let client = WebSocketTransport::connect(&url, 1024, Duration::from_secs(15));
    let server = async {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut header = [0; 5];
        stream.read_exact(&mut header).await.unwrap();
        assert_eq!(header[0], 0x16);

        // TCP 수신이 나뉘어도 첫 TLS 레코드의 끝까지 읽어 SNI 확인
        let length = u16::from_be_bytes([header[3], header[4]]);
        let mut record = vec![0; usize::from(length)];
        stream.read_exact(&mut record).await.unwrap();
        assert_eq!(record.first(), Some(&0x01));
        assert!(record.windows(9).any(|bytes| bytes == b"localhost"));
    };

    let (result, ()) = time::timeout(Duration::from_secs(20), async {
        tokio::join!(client, server)
    })
    .await
    .unwrap();
    assert!(matches!(result, Err(ClientError::Transport)));
}

// 코덱 제어 Ping에는 Pong으로 응답
// 바이너리 데이터는 프로토콜 오류로 거부
#[tokio::test]
async fn local_codec_handles_ping_pong_and_rejects_binary() {
    let (url, server) = serve(|mut ws| {
        ws.send(Message::Ping(vec![1, 2, 3].into())).unwrap();
        ws.send(Message::Pong(vec![4].into())).unwrap();
        ws.send(Message::Text("synthetic-event".into())).unwrap();
        let reply = ws.read().unwrap();
        assert!(matches!(reply, Message::Pong(payload) if payload.as_ref() == [1, 2, 3]));
        ws.send(Message::Binary(vec![0, 1].into())).unwrap();
    });
    let mut transport = connect(&url, 1024).await;
    assert_eq!(transport.receive().await.unwrap(), "synthetic-event");
    assert!(matches!(
        transport.receive().await,
        Err(ClientError::Protocol("unsupported binary WebSocket frame"))
    ));
    server.join().unwrap();
}

// 종료 프레임, 큰 단일 프레임, 합치면 상한을 넘는 조각과 종료 프레임 없는 연결 해제는 수신 실패이며
// 이어지는 닫기도 실패
#[tokio::test]
async fn local_codec_close_and_oversized_message_fail() {
    for case in ["close", "frame", "message", "disconnect"] {
        let (url, server) = serve(move |mut ws| {
            match case {
                "frame" => ws.send(Message::Text("x".repeat(65).into())).unwrap(),
                "message" => {
                    for (opcode, last) in [(Data::Text, false), (Data::Continue, true)] {
                        ws.send(Message::Frame(Frame::message(
                            vec![b'x'; 40],
                            OpCode::Data(opcode),
                            last,
                        )))
                        .unwrap();
                    }
                },
                // 종료 프레임 없이 연결 해제
                "disconnect" => return,
                _ => ws.close(None).unwrap(),
            }
            while ws.read().is_ok() {}
        });
        let mut transport = connect(&url, 64).await;
        assert!(
            matches!(transport.receive().await, Err(ClientError::Transport)),
            "{case}"
        );
        // 상대가 닫았거나 실패로 버린 연결의 종료는 전송 실패
        assert!(
            matches!(transport.close().await, Err(ClientError::Transport)),
            "{case}"
        );
        drop(transport);
        server.join().unwrap();
    }
}

// 상한을 넘는 송신은 서버에 보내지 않고 잘못된 요청으로 거부하며 연결은 유지
#[tokio::test]
async fn oversized_outgoing_message_is_not_sent() {
    let (url, server) = serve(|mut ws| ws.read().unwrap().into_text().unwrap().to_string());
    let mut transport = connect(&url, 64).await;
    let large = format!("{{\"trnm\":\"LOGIN\",\"token\":\"{}\"}}", "x".repeat(64));
    assert!(matches!(
        transport.send(large).await,
        Err(ClientError::InvalidRequest("WebSocket frame too large"))
    ));
    transport.send("{\"trnm\":\"PING\"}".into()).await.unwrap();
    assert_eq!(server.join().unwrap(), "{\"trnm\":\"PING\"}");
}

// Ping이나 Pong만 계속 보내는 상대는 세션의 수신 경로가 작업 기한에서 종료
#[tokio::test]
async fn control_only_peer_is_cut_off_by_the_session_deadline() {
    let timeout = Duration::from_millis(500);
    for (operation, control) in [
        ("login", Message::Ping(Vec::new().into())),
        ("call", Message::Ping(Vec::new().into())),
        ("next_event", Message::Ping(Vec::new().into())),
        ("next_event", Message::Pong(Vec::new().into())),
        ("close", Message::Ping(Vec::new().into())),
    ] {
        let (url, server) = serve(move |mut ws| {
            if operation != "login" {
                ws.read().unwrap();
                ws.send(Message::Text(LOGIN_REPLY.into())).unwrap();
            }
            if matches!(operation, "login" | "call") {
                ws.read().unwrap();
            }
            let mut controls = 0_usize;
            while ws.send(control.clone()).is_ok() {
                controls += 1;
            }
            controls
        });
        let options = SessionOptions {
            timeout,
            ..Default::default()
        };
        let mut session = WsSession::new(connect(&url, 1024).await, options).unwrap();
        let token = Secret::new("synthetic".into());
        if operation != "login" {
            session.login(&token).await.unwrap();
        }

        let started = Instant::now();
        let result = time::timeout(Duration::from_secs(5), async {
            match operation {
                "login" => session.login(&token).await,
                "call" => session.call(&Ka10171Request::default()).await.map(drop),
                "next_event" => session.next_event().await.map(drop),
                _ => session.close().await,
            }
        })
        .await;

        assert!(
            matches!(result, Ok(Err(ClientError::Transport))),
            "{operation}: {result:?}"
        );
        assert!(started.elapsed() >= timeout, "{operation}");
        drop(session);
        // 제어 프레임의 개수가 아니라 기한으로 끝났음을 1,000개를 넘는 전송으로 확인
        assert!(server.join().unwrap() > 1000, "{operation}");
    }
}

// 시험 CA는 명시적으로 신뢰하고 URL의 호스트가 인증서와 일치할 때만 업그레이드 성공
#[tokio::test]
async fn certificate_chain_and_server_name_are_verified() {
    let trusted = Arc::new(trusted());
    for (host, certificate, config, accepted) in [
        ("localhost", SERVER, None, false),
        ("localhost", SERVER, Some(trusted.clone()), true),
        ("localhost", OTHER_SERVER, Some(trusted.clone()), false),
        ("127.0.0.1", SERVER, Some(trusted), false),
    ] {
        let listener = AsyncTcpListener::bind((host, 0)).await.unwrap();
        let url = format!("wss://{host}:{}/", listener.local_addr().unwrap().port());
        let client = async {
            match config {
                Some(config) => open(&url, 1024, config).await.map(drop),
                None => WebSocketTransport::connect(&url, 1024, Duration::from_secs(15))
                    .await
                    .map(drop),
            }
        };
        let server = async {
            let (stream, _) = listener.accept().await.unwrap();
            let tls = tls_acceptor(certificate).accept(stream).await;
            assert_eq!(tls.is_ok(), accepted, "{url}");
            if let Ok(stream) = tls {
                WebSocket::accept(stream, &[]).await.unwrap();
            }
        };

        let (result, ()) = time::timeout(Duration::from_secs(20), async {
            tokio::join!(client, server)
        })
        .await
        .unwrap();
        if accepted {
            result.unwrap();
        } else {
            assert!(matches!(result, Err(ClientError::Protocol(_))), "{url}");
        }
    }

    // 연결하면서 전역 provider를 설치하지 않음
    assert!(CryptoProvider::get_default().is_none());
}

#[tokio::test]
async fn recovery_stops_on_certificate_failure() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use kelson_http_client::{Token, TokenSource};

    use crate::runtime::ws::recovery::{RecoveryOptions, WsRecovery, WsTransportFactory};

    struct LocalFactory(String, Arc<AtomicUsize>);

    #[async_trait]
    impl WsTransportFactory for LocalFactory {
        type Transport = WebSocketTransport;

        async fn connect(&mut self) -> Result<Self::Transport, ClientError> {
            assert_eq!(self.1.fetch_add(1, Ordering::SeqCst), 0);
            WebSocketTransport::connect(&self.0, 1024, Duration::from_secs(5)).await
        }
    }

    let listener = AsyncTcpListener::bind(("localhost", 0)).await.unwrap();
    let url = format!("wss://localhost:{}/", listener.local_addr().unwrap().port());
    let calls = Arc::new(AtomicUsize::new(0));
    let tokens =
        TokenSource::builder(|_| async { Ok(Token::new("synthetic".try_into()?)) }).build();
    let mut recovery = WsRecovery::new(
        LocalFactory(url, calls.clone()),
        tokens,
        SessionOptions::default(),
        RecoveryOptions {
            backoff: Duration::ZERO,
            ..Default::default()
        },
    )
    .unwrap();
    let serve = async {
        let (socket, _) = listener.accept().await.unwrap();
        assert!(tls_acceptor(SERVER).accept(socket).await.is_err());
    };
    let (result, ()) = time::timeout(Duration::from_secs(10), async {
        tokio::join!(recovery.recover(), serve)
    })
    .await
    .unwrap();
    assert!(matches!(result, Err(ClientError::Protocol(_))));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}
