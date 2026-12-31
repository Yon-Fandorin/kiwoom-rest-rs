//! 차트·업종 조회의 요청·행·응답 타입을 만드는 매크로

macro_rules! request {
    (
        $(#[$doc:meta])+ $name:ident,
        $(#[$error:meta])+
        {$($required:ident => ($rmax:expr, $rcodes:expr, $rdate:expr)),* $(,)?},
        {$($optional:ident => ($omax:expr, $ocodes:expr, $odate:expr)),* $(,)?}
    ) => {
        $(#[$doc])+
        #[derive(Debug, Clone, Serialize, Deserialize)]
        pub struct $name {
            $(pub $required: String,)*
            $(
                #[serde(default, skip_serializing_if = "Option::is_none")]
                pub $optional: Option<String>,
            )*
        }

        impl $name {
            /// 차트·업종 조회에 필요한 필드와 지정한 선택 조건 검사
            ///
            /// # Errors
            ///
            $(#[$error])+
            pub fn validate(&self) -> Result<(), ClientError> {
                $(check_field(Some(&self.$required), true, $rmax, $rcodes, $rdate)?;)*
                $(check_field(self.$optional.as_deref(), false, $omax, $ocodes, $odate)?;)*
                Ok(())
            }
        }
    }
}

macro_rules! raw_row {
    ($(#[$doc:meta])+ $name:ident {$($field:ident => $wire:literal),* $(,)?}) => {
        $(#[$doc])+
        #[derive(Debug, Clone, Default, Serialize, Deserialize)]
        #[non_exhaustive]
        pub struct $name {
            $(
                #[serde(rename=$wire, default, skip_serializing_if="Option::is_none")]
                pub $field: Option<String>,
            )*
            /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
            #[serde(flatten)]
            pub extra: BTreeMap<String, serde_json::Value>,
        }
    }
}

macro_rules! response {
    ($(#[$doc:meta])+ $name:ident {$($field:ident => $wire:literal),* $(,)?} {$($list:ident => $row:ident),* $(,)?}) => {
        $(#[$doc])+
        #[derive(Debug, Clone, Default, Serialize, Deserialize)]
        #[non_exhaustive]
        pub struct $name {
            $(
                #[serde(rename=$wire, default, skip_serializing_if="Option::is_none")]
                pub $field: Option<String>,
            )*
            $(
                #[serde(default, skip_serializing_if="Option::is_none")]
                pub $list: Option<Vec<$row>>,
            )*
            /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
            #[serde(flatten)]
            pub extra: BTreeMap<String, serde_json::Value>,
        }
    }
}
