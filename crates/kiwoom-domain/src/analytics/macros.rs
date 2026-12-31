//! 분석 조회의 요청·응답·행 타입과 검증을 만드는 매크로

// 매크로를 호출하는 모듈의 비공개 범위에서 검증 함수와 DTO에 필요한 타입을 가져와 사용
macro_rules! endpoint {
    (
        #[doc = $guide:literal]
        $req:ident, $res:ident, $row:ident, $id:literal,
        $(#[$error:meta])+
        required { $( $required:ident: ($rmax:expr, $rcodes:expr, $rdate:expr) ),* $(,)? },
        optional { $( $optional:ident: ($omax:expr, $ocodes:expr, $odate:expr) ),* $(,)? },
        $( arrays { $( $array:ident: $arraytype:ty ),* $(,)? } )?
        scalars { $( $scalar:ident $( => $scalar_wire:literal )? ),* $(,)? },
        $list:ident { $( $field:ident $( => $field_wire:literal )? ),* $(,)? }
    ) => {
        #[doc = concat!($guide, " 요청")]
        #[derive(Debug, Clone, Serialize, Deserialize)]
        pub struct $req {
            $(
                pub $required: String,
            )*
            $(
                #[serde(default, skip_serializing_if = "Option::is_none")]
                pub $optional: Option<String>,
            )*
            $(
                $(
                    #[serde(default, skip_serializing_if = "Option::is_none")]
                    pub $array: Option<Vec<$arraytype>>,
                )*
            )?
        }

        impl $req {
            /// 필드와 입력 조합을 차례로 검사해 첫 오류 반환
            ///
            /// # Errors
            ///
            /// 입력 조합을 검사하기 위해 요청을 JSON으로 직렬화할 수 없으면 오류 반환
            ///
            $(#[$error])+
            pub fn validate(&self) -> Result<(), ClientError> {
                $(
                    field_guard(
                        $id,
                        stringify!($required),
                        &self.$required,
                        $rmax,
                        $rcodes,
                        $rdate,
                    )?;
                )*
                $(
                    if let Some(value) = &self.$optional {
                        field_guard(
                            $id,
                            stringify!($optional),
                            value,
                            $omax,
                            $ocodes,
                            $odate,
                        )?;
                    }
                )*
                $(
                    $(
                        if let Some(items) = &self.$array {
                            for item in items {
                                item.validate()?;
                            }
                        }
                    )*
                )?

                validate_relations($id, self)
            }
        }

        #[doc = concat!($guide, " 응답 행")]
        #[derive(Debug, Clone, Default, Serialize, Deserialize)]
        #[non_exhaustive]
        pub struct $row {
            $(
                #[serde(default, skip_serializing_if = "Option::is_none")]
                $( #[serde(rename = $field_wire)] )?
                pub $field: Option<String>,
            )*
            /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
            #[serde(flatten)]
            pub extra: BTreeMap<String, serde_json::Value>,
        }

        #[doc = concat!($guide, " 응답")]
        #[derive(Debug, Clone, Default, Serialize, Deserialize)]
        #[non_exhaustive]
        pub struct $res {
            $(
                #[serde(default, skip_serializing_if = "Option::is_none")]
                $( #[serde(rename = $scalar_wire)] )?
                pub $scalar: Option<String>,
            )*
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub $list: Option<Vec<$row>>,
            /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
            #[serde(flatten)]
            pub extra: BTreeMap<String, serde_json::Value>,
        }

    }
}
