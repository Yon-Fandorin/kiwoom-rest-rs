use async_trait::async_trait;
use kiwoom_core::{ClientError, Secret};
use serde_json::json;

use super::{Client, TokenRequest, Transport};
use crate::rest::{ClientOptions, HttpRequest, HttpResponse};

#[tokio::test]
async fn direct_issue_rejects_whitespace_only_bearer_token() {
    struct BlankToken;

    #[async_trait]
    impl Transport for BlankToken {
        async fn execute(&self, _: HttpRequest) -> Result<HttpResponse, ClientError> {
            Ok(HttpResponse {
                status: 200,
                headers: Default::default(),
                body: json!({
                    "return_code": 0, "expires_dt": "20270101000000",
                    "token_type": "Bearer", "token": "   "
                }),
            })
        }
    }

    let client = Client::new(BlankToken, ClientOptions::default()).unwrap();
    let request = TokenRequest::new(
        Secret::new("offline-key".into()),
        Secret::new("offline-secret".into()),
    );

    assert!(matches!(
        client.token(&request).await,
        Err(ClientError::Protocol("invalid token type or empty token"))
    ));
}
