//! 미국주식 선택 조건과 시세 조회 요청 매크로

macro_rules! optional_request {
    ($(#[$doc:meta])+ $name:ident {$($field:ident),* $(,)?}) => {
        $(#[$doc])+
        #[derive(Debug, Clone, Default, Serialize, Deserialize)]
        pub struct $name {
            $(
                /// 선택 조건의 원본 문자열
                /// 생략한 조건은 전송하지 않음
                #[serde(skip_serializing_if = "Option::is_none")]
                pub $field: Option<String>,
            )*
        }
    }
}

macro_rules! us_quote_request {
    ($(#[$doc:meta])+ $name:ident) => {
        $(#[$doc])+
        #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
        pub struct $name {
            /// 요청에 사용할 거래소 구분값
            pub stex_tp: UsExchange,
            /// 그대로 전송할 종목코드
            pub stk_cd: String,
        }

        impl $name {
            /// 전송 전에 종목코드가 비었거나 공백뿐인지 검사
            ///
            /// # Errors
            ///
            /// 종목코드가 비었거나 공백뿐이면 거부
            pub fn validate(&self) -> Result<(), ClientError> {
                nonempty(&self.stk_cd)
            }
        }
    };
}
