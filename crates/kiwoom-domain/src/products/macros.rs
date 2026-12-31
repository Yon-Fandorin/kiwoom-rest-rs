//! 상품 조회의 요청·응답 타입을 만드는 매크로

macro_rules! fields {
    ($(#[$doc:meta])+ $name:ident {$($f:ident),* $(,)?}) => {
        $(#[$doc])+
        #[derive(Debug, Clone, Default, Serialize, Deserialize)]
        #[non_exhaustive]
        pub struct $name {
            $(
                #[serde(default, skip_serializing_if="Option::is_none")]
                pub $f: Option<String>,
            )*
            /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
            #[serde(flatten)]
            pub extra: BTreeMap<String, serde_json::Value>,
        }
    };
}

macro_rules! response {
    ($(#[$doc:meta])+ $name:ident {$($f:ident),*} $list:ident: $row:ident) => {
        $(#[$doc])+
        #[derive(Debug, Clone, Default, Serialize, Deserialize)]
        #[non_exhaustive]
        pub struct $name {
            $(
                #[serde(default, skip_serializing_if="Option::is_none")]
                pub $f: Option<String>,
            )*
            #[serde(default, skip_serializing_if="Option::is_none")]
            pub $list: Option<Vec<$row>>,
            /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
            #[serde(flatten)]
            pub extra: BTreeMap<String, serde_json::Value>,
        }
    };
}

macro_rules! request {
    ($(#[$doc:meta])+ $name:ident {$($f:ident:$ty:ty),* $(,)?} $(#[$error:meta])+ $r:ident $body:block) => {
        $(#[$doc])+
        #[derive(Debug, Clone, Serialize, Deserialize)]
        pub struct $name {
            $(pub $f: $ty,)*
        }

        impl $name {
            /// 전송 전에 상품 조회 조건 검사
            ///
            /// # Errors
            ///
            $(#[$error])+
            pub fn validate(&self) -> Result<(), ClientError> {
                let $r = self;
                $body;
                Ok(())
            }
        }
    };
}

// 검사 범위와 API별 오류 문구에 같은 경곗값 사용
macro_rules! time_range {
    ($min:literal, $max:literal, $($error:ident => $prefix:literal),+ $(,)?) => {
        const MIN_TIME: u8 = $min;
        const MAX_TIME: u8 = $max;
        $(const $error: &str = concat!($prefix, stringify!($min), "..", stringify!($max));)+
    };
}

macro_rules! stock_request {
    ($(#[$doc:meta] $name:ident),+) => {
        $(
            request!(
                #[$doc]
                $name { stk_cd: String }
                /// 종목코드가 공백뿐이거나 문자 수가 6이 아니면 거부
                r {
                    validate_stock_code(&r.stk_cd)?;
                }
            );
        )+
    };
}
