//! 같은 TR의 페이지와 재전송이 공유하는 호출 한도

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, PoisonError},
};

use kelson_http_client::{RateLimit, RequestBuilder};
use kiwoom_domain::registry::published_limits;

#[derive(Clone, Default)]
pub struct Limits(Arc<Mutex<HashMap<&'static str, Vec<RateLimit>>>>);

impl Limits {
    pub fn apply(&self, api_id: &'static str, request: RequestBuilder) -> RequestBuilder {
        let mut limits = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let entries = limits.entry(api_id).or_insert_with(|| {
            published_limits(api_id)
                .iter()
                .map(|limit| RateLimit::new(limit.calls, limit.window))
                .collect()
        });
        entries.iter().fold(request, RequestBuilder::rate_limit)
    }
}
