//! 시장 조회의 응답과 목록 행 타입을 만드는 매크로

macro_rules! fields {
    ($(#[$doc:meta])+ $name:ident {$($field:ident $(=> $wire:literal)?),* $(,)?}) => {
        $(#[$doc])+
        #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
        #[non_exhaustive]
        pub struct $name {
            $(
                /// 원본 문자열
                /// 생략값과 빈 문자열 구분
                #[serde(default, skip_serializing_if = "Option::is_none" $(, rename = $wire)?)]
                pub $field: Option<String>,
            )*
            /// 타입에 선언되지 않은 브로커 응답 필드
            #[serde(flatten)]
            pub extra: BTreeMap<String, serde_json::Value>,
        }
    };
}

macro_rules! collection {
    ($(#[$doc:meta])+ $name:ident, $key:ident, $row:ty) => {
        $(#[$doc])+
        ///
        /// 생략된 목록과 빈 목록을 구분하고 알 수 없는 필드를 보존하는 응답
        #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
        #[non_exhaustive]
        pub struct $name {
            /// 원본 응답 목록
            /// 생략된 목록을 빈 목록으로 바꾸지 않음
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub $key: Option<Vec<$row>>,
            /// 타입에 선언되지 않은 브로커 응답 필드
            #[serde(flatten)]
            pub extra: BTreeMap<String, serde_json::Value>,
        }
    };
}
