//! 조건검색 8종은 표의 POST 표기와 달리 `/api/websocket`에서 JSON으로 요청
//! 소켓·인증·구독 재실행은 제공하지 않음
//!
//! 다음 페이지는 호출자가 직접 요청
//! `ka10174`·`usa20291`은 `seq` 상한이 명시되지 않아 검색 요청의 길이 제한을 적용하지 않음
//! `usa20290`의 초기 결과는 거래소 키가 `stexTp`이고 일회성 `usa20281`에서는 `stex_tp`

mod notifications;
mod requests;
mod responses;

pub use notifications::{
    ConditionRealtimeItem, ConditionRealtimeResponse, ConditionRealtimeValues,
    decode_condition_realtime,
};
pub use requests::{
    CONTRACT_IDS, ConditionService, Ka10171Request, Ka10172Request, Ka10173Request, Ka10174Request,
    Usa20280Request, Usa20281Request, Usa20290Request, Usa20291Request,
};
pub use responses::{
    ConditionFrame, Ka10171Response, Ka10171Row, Ka10172Response, Ka10172Row, Ka10173Response,
    Ka10173Row, Ka10174Response, Usa20280Response, Usa20280Row, Usa20281Response, Usa20281Row,
    Usa20290Response, Usa20290Row, Usa20291Response, decode_ka10171, decode_ka10172,
    decode_ka10173, decode_ka10174, decode_usa20280, decode_usa20281, decode_usa20290,
    decode_usa20291,
};
