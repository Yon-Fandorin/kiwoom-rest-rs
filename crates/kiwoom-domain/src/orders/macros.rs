//! 주문 요청·응답 타입을 만드는 매크로

macro_rules! request {
    (
        $(#[$doc:meta])+ $name:ident {
            $($required:ident:$max:literal),* ; $($optional:ident:$omax:expr),*
        }
        $(#[$error:meta])+ validate $validator:expr
    ) => {
        $(#[$doc])+
        #[derive(Debug, Clone, Serialize, Deserialize)]
        #[serde(deny_unknown_fields)]
        pub struct $name {
            $(pub $required: String,)*
            $(
                #[serde(skip_serializing_if = "Option::is_none")]
                pub $optional: Option<String>,
            )*
        }

        impl $name {
            /// 전송 전 주문·조회 요청의 필드와 입력 조합 검사
            ///
            /// # Errors
            ///
            /// 필수값이 비었거나 공백뿐이거나 필드별 최대 문자 수를 넘으면 거부
            ///
            $(#[$error])+
            pub fn validate(&self) -> Result<(), ClientError> {
                $(text(&self.$required, $max)?;)*
                $(
                    if let Some(v) = &self.$optional {
                        if v.chars().count() > $omax {
                            return Err(ClientError::InvalidRequest("optional order field too long"));
                        }
                    }
                )*
                ($validator)(self)
            }
        }
    };
}

macro_rules! response {
    ($(#[$doc:meta])+ $name:ident { $($field:ident),* }) => {
        $(#[$doc])+
        #[derive(Debug, Clone, Default, Serialize, Deserialize)]
        #[non_exhaustive]
        pub struct $name {
            $(
                #[serde(skip_serializing_if = "Option::is_none")]
                pub $field: Option<String>,
            )*
            /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
            #[serde(flatten)]
            pub extra: BTreeMap<String, serde_json::Value>
        }
    };
}
