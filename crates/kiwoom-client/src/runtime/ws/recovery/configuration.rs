//! 확인된 구독 설정의 변경안·한도·ACK 검증
//!
//! 연결·시계·공백은 다루지 않음

use std::collections::BTreeMap;

use crate::{
    ClientError,
    domain::ws::{
        conditions::{Ka10173Request, Usa20290Request},
        subscription::{
            RealtimeSubscription, RefreshMode, RegistrationAcknowledgement, SubscriptionAction,
            SubscriptionEntry,
        },
    },
    runtime::ws::session::{WsReply, WsRequest},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConditionMarket {
    Domestic,
    Us,
}

#[derive(Clone)]
pub enum ConditionSubscription {
    Domestic(Ka10173Request),
    Us(Usa20290Request),
}

#[derive(Default)]
pub struct ConfirmedConfiguration {
    feeds: BTreeMap<String, Vec<SubscriptionEntry>>,
    conditions: BTreeMap<(ConditionMarket, String), ConditionSubscription>,
}

impl ConfirmedConfiguration {
    pub fn group_count(&self) -> usize {
        self.feeds.len()
    }

    pub fn entry_count(&self) -> usize {
        self.feeds.values().map(Vec::len).sum()
    }

    pub fn condition_count(&self) -> usize {
        self.conditions.len()
    }

    pub fn feed_groups(&self) -> impl Iterator<Item = (&String, &Vec<SubscriptionEntry>)> {
        self.feeds.iter()
    }

    pub fn condition_subscriptions(
        &self,
    ) -> impl Iterator<Item = (&(ConditionMarket, String), &ConditionSubscription)> {
        self.conditions.iter()
    }

    /// 한 그룹의 전체 항목을 교체하는 복구용 REG 생성
    ///
    /// # Errors
    ///
    /// 그룹 번호나 항목 목록이 등록 조건을 충족하지 않으면 오류
    pub fn replay_request(
        group: &str,
        entries: &[SubscriptionEntry],
    ) -> Result<RealtimeSubscription, ClientError> {
        RealtimeSubscription::new(
            SubscriptionAction::Register,
            group,
            RefreshMode::ReplaceGroup,
            entries.to_vec(),
        )
    }

    pub fn proposed_feed_change(
        &self,
        request: &RealtimeSubscription,
        max_groups: usize,
        max_entries: usize,
        max_frame_bytes: usize,
    ) -> Result<BTreeMap<String, Vec<SubscriptionEntry>>, ClientError> {
        request.validate()?;
        check_frame_size(request, max_frame_bytes)?;
        let mut proposed = self.feeds.clone();
        let group = request.group().to_owned();
        let entries = request.atomic_entries();
        match request.action() {
            SubscriptionAction::Register => {
                let existing = proposed.entry(group).or_default();
                if matches!(request.refresh_mode(), RefreshMode::ReplaceGroup) {
                    existing.clear();
                }
                for entry in entries {
                    let key = serde_json::to_value(&entry).map_err(|_| {
                        ClientError::InvalidRequest("subscription serialization failed")
                    })?;
                    if !existing
                        .iter()
                        .any(|e| serde_json::to_value(e).ok().as_ref() == Some(&key))
                    {
                        existing.push(entry);
                    }
                }
            },
            SubscriptionAction::Remove => {
                // refresh=0 + REMOVE나 와일드카드 제거의 의미를 임의로 해석하지 않음
                // 확인 응답을 받은 항목과 정확히 일치할 때만 제거
                if matches!(request.refresh_mode(), RefreshMode::ReplaceGroup) {
                    return Err(ClientError::InvalidRequest(
                        "recovery REMOVE requires keep-group mode",
                    ));
                }
                let existing = proposed
                    .get_mut(&group)
                    .ok_or(ClientError::InvalidRequest("unknown subscription removal"))?;
                for entry in entries {
                    let key = serde_json::to_value(&entry).map_err(|_| {
                        ClientError::InvalidRequest("subscription serialization failed")
                    })?;
                    let index = existing
                        .iter()
                        .position(|e| serde_json::to_value(e).ok().as_ref() == Some(&key))
                        .ok_or(ClientError::InvalidRequest("unknown subscription removal"))?;
                    existing.remove(index);
                }
                if existing.is_empty() {
                    proposed.remove(&group);
                }
            },
        }
        if proposed.len() > max_groups
            || proposed.values().map(Vec::len).sum::<usize>() + self.conditions.len() > max_entries
        {
            return Err(ClientError::InvalidRequest(
                "subscription recovery capacity exceeded",
            ));
        }

        // 재연결 시 그룹 전체를 REG 한 번으로 복구할 수 있어야 변경 허용
        if let Some(entries) = proposed.get(request.group()) {
            let replay = Self::replay_request(request.group(), entries)?;
            check_frame_size(&replay, max_frame_bytes)?;
        }

        Ok(proposed)
    }

    pub fn commit_feed_change(&mut self, proposed: BTreeMap<String, Vec<SubscriptionEntry>>) {
        self.feeds = proposed;
    }

    pub fn check_domestic_exchange(
        &self,
        request: &Ka10173Request,
        key: &(ConditionMarket, String),
    ) -> Result<(), ClientError> {
        if let Some(ConditionSubscription::Domestic(existing)) = self.conditions.get(key)
            && existing.stex_tp != request.stex_tp
        {
            return Err(ClientError::InvalidRequest(
                "clear domestic condition before changing exchange",
            ));
        }
        Ok(())
    }

    pub fn check_condition_change<Q: WsRequest>(
        &self,
        request: &Q,
        key: &(ConditionMarket, String),
        adding: bool,
        max_entries: usize,
        max_frame_bytes: usize,
    ) -> Result<(), ClientError> {
        request.validate()?;
        if !adding && !self.conditions.contains_key(key) {
            return Err(ClientError::InvalidRequest("unknown condition removal"));
        }
        if adding
            && !self.conditions.contains_key(key)
            && self.entry_count() + self.conditions.len() >= max_entries
        {
            return Err(ClientError::InvalidRequest(
                "subscription recovery capacity exceeded",
            ));
        }
        check_frame_size(request, max_frame_bytes)
    }

    pub fn commit_condition_change(
        &mut self,
        key: (ConditionMarket, String),
        change: Option<ConditionSubscription>,
    ) {
        if let Some(change) = change {
            self.conditions.insert(key, change);
        } else {
            self.conditions.remove(&key);
        }
    }

    pub fn confirmed_ack(reply: &WsReply<RegistrationAcknowledgement>) -> Result<(), ClientError> {
        if !reply.acknowledged {
            return Err(ClientError::Protocol(
                "unconfirmed subscription acknowledgement",
            ));
        }
        Ok(())
    }

    pub fn condition_ack<R>(reply: &WsReply<R>, seq: &str) -> Result<(), ClientError> {
        if !reply.acknowledged {
            return Err(ClientError::Protocol(
                "unconfirmed condition acknowledgement",
            ));
        }
        if reply
            .raw
            .get("seq")
            .is_some_and(|v| v.as_str() != Some(seq))
        {
            return Err(ClientError::Protocol(
                "condition acknowledgement sequence mismatch",
            ));
        }
        Ok(())
    }
}

fn check_frame_size(request: &impl WsRequest, max_frame_bytes: usize) -> Result<(), ClientError> {
    let frame = serde_json::to_vec(request)
        .map_err(|_| ClientError::InvalidRequest("subscription serialization failed"))?;
    if frame.len() > max_frame_bytes {
        return Err(ClientError::InvalidRequest("WebSocket frame too large"));
    }
    Ok(())
}
