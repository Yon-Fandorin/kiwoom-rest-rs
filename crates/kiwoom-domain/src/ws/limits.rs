//! 국내 실시간 구독의 그룹·종목 길이와 오류 문구

// 기존 오류 문구의 영문 수사로 검사 길이도 결정
macro_rules! byte_limit {
    (three) => {
        3
    };
    (four) => {
        4
    };
    (six) => {
        6
    };
    ($limit:ident, $error:ident, $prefix:literal, $size:ident, $suffix:literal) => {
        pub const $limit: usize = byte_limit!($size);
        pub const $error: &str = concat!($prefix, stringify!($size), $suffix);
    };
}

byte_limit!(
    DOMESTIC_GROUP_MAX_BYTES,
    GROUP_TOO_LONG,
    "domestic realtime group exceeds length ",
    four,
    ""
);
byte_limit!(
    ELW_CODE_BYTES,
    INVALID_ELW,
    "ELW code must contain ",
    six,
    " characters"
);
byte_limit!(
    INDUSTRY_CODE_BYTES,
    INVALID_INDUSTRY,
    "industry code must contain ",
    three,
    " digits"
);

pub const DOMESTIC_ITEM_MAX_BYTES: usize = 200;
