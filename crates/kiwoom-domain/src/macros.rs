//! 여러 계약이 공유하는 선택값 선언

macro_rules! wire_enum {
    ($(#[$doc:meta])+ $name:ident {$($variant:ident => $value:literal),+ $(,)?}) => {
        $(#[$doc])+
        #[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
        #[non_exhaustive]
        pub enum $name {
            $(
                #[doc = concat!("브로커 문자열 `", $value, "`에 대응하는 선택값")]
                #[serde(rename = $value)]
                $variant,
            )+
        }
    };
}
