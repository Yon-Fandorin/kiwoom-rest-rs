//! 국내 종목코드 조회와 필수 필드 요청 매크로

macro_rules! required_request {
    ($(#[$doc:meta])+ $name:ident {$($field:ident:$ty:ty),* $(,)?}) => {
        $(#[$doc])+
        #[derive(Debug, Clone, Serialize, Deserialize)]
        pub struct $name {
            $(
                /// 브로커 요청에 전달할 필수 입력값
                pub $field: $ty,
            )*
        }
    }
}

macro_rules! stock_request {
    ($(#[$doc:meta])+ $name:ident, $max:literal) => {
        $(#[$doc])+
        #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
        pub struct $name {
            /// 그대로 전송할 종목코드
            pub stk_cd: String,
        }

        impl $name {
            /// 전송 전에 문서에 명시된 종목코드 제약 검사
            ///
            /// # Errors
            ///
            #[doc = concat!("종목코드가 비었거나 공백뿐이거나 ", $max, "자를 넘으면 거부")]
            pub fn validate(&self) -> Result<(), ClientError> {
                bounded(&self.stk_cd, $max)
            }
        }
    };
}
