use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    sync::mpsc::{self, error::TryRecvError},
    task::JoinHandle,
};

use super::*;

pub struct Server {
    base: String,
    requests: mpsc::UnboundedReceiver<String>,
    task: JoinHandle<()>,
}

impl Drop for Server {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Server {
    pub async fn start<const N: usize>(replies: [String; N]) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let (send, requests) = mpsc::unbounded_channel();
        let task = tokio::spawn(async move {
            let mut replies = replies.into_iter();
            loop {
                let (mut stream, _) = listener.accept().await.unwrap();
                send.send(read_request(&mut stream).await).unwrap();
                let reply = replies.next().unwrap_or_else(ok);
                // 본문 한도 초과 시 클라이언트가 먼저 닫을 수 있는 연결
                let _ = stream.write_all(reply.as_bytes()).await;
            }
        });
        Self {
            base,
            requests,
            task,
        }
    }

    pub fn transport(
        &self,
        auth: HttpAuth,
        options: HttpOptions,
        clock: impl Clock + Clone + 'static,
    ) -> HttpTransport {
        HttpTransport::build(
            &self.base,
            auth,
            options,
            clock,
            tls::client_config().unwrap(),
        )
        .unwrap()
    }

    pub fn client(&self, auth: HttpAuth) -> Client<HttpTransport> {
        Client::new(
            self.transport(auth, fast(), SystemClock),
            ClientOptions {
                writes: WritePolicy::ExplicitOptIn,
                ..Default::default()
            },
        )
        .unwrap()
    }

    pub async fn next(&mut self) -> String {
        time::timeout(Duration::from_secs(5), self.requests.recv())
            .await
            .unwrap()
            .unwrap()
    }

    pub fn no_more(&mut self) {
        assert!(matches!(self.requests.try_recv(), Err(TryRecvError::Empty)));
    }
}

pub async fn read_request(stream: &mut (impl AsyncRead + Unpin)) -> String {
    let mut raw = Vec::new();
    let mut buf = [0; 1024];
    loop {
        let count = stream.read(&mut buf).await.unwrap();
        assert!(count > 0 && raw.len() < 16384);
        raw.extend_from_slice(&buf[..count]);
        let Some(end) = raw.windows(4).position(|part| part == b"\r\n\r\n") else {
            continue;
        };
        let header = String::from_utf8_lossy(&raw[..end]).to_ascii_lowercase();
        let length: usize = header
            .lines()
            .find_map(|s| s.strip_prefix("content-length: "))
            .unwrap()
            .parse()
            .unwrap();
        if raw.len() >= end + 4 + length {
            return String::from_utf8(raw).unwrap();
        }
    }
}

pub fn reply(status: u16, headers: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status} Test\r\n{headers}Connection: close\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
}

pub fn ok() -> String {
    reply(200, "", r#"{"return_code":0}"#)
}
