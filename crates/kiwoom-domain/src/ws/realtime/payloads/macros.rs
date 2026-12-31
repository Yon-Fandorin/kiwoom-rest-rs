//! 피드별 FID 값 타입을 만드는 매크로

macro_rules! values {
    ($(#[$doc:meta])+ $name:ident {$($field:ident => $fid:literal),+ $(,)?}) => {
        $(#[$doc])+
        ///
        /// 알려진 FID는 원문 문자열로, 나머지 FID는 JSON 값으로 보존하는 피드 계약
        /// 생략된 값은 `None`
        /// 빈 문자열·부호·패딩은 그대로 보존
        /// 숫자·가격·수량의 단위나 의미를 변환하지 않음
        #[derive(Debug, Clone, Default, Serialize, Deserialize)]
        #[non_exhaustive]
        pub struct $name {
            $(
                #[doc = concat!("FID `", $fid, "`의 원문 문자열")]
                #[serde(rename = $fid, default, skip_serializing_if = "Option::is_none")]
                pub $field: Option<String>,

            )+

            /// 이 계약에 없는 FID와 해당 JSON 값
            #[serde(flatten)]
            pub unknown_fids: BTreeMap<String, Value>,
        }

        impl $name {
            /// 이 피드에서 타입이 정의된 FID 목록
            /// 선언 순서 유지
            pub const FIDS: &[&str] = &[$($fid),+];
        }
    };
}

// 국내 0D와 미국 FT 공개 표에서 숫자 FID가 같은 필드만 공유
// 호가 10단계의 60개 필드 외에 호가 시각과 매도·매수 총잔량 및 증감도 포함
macro_rules! order_book {
    ($(#[$doc:meta])+ $name:ident {$($field:ident=>$fid:literal),* $(,)?}) => {
        values!($(#[$doc])+ $name {
            quote_time => "21",
            ask_price_1 => "41",
            ask_quantity_1 => "61",
            ask_previous_change_1 => "81",
            bid_price_1 => "51",
            bid_quantity_1 => "71",
            bid_previous_change_1 => "91",
            ask_price_2 => "42",
            ask_quantity_2 => "62",
            ask_previous_change_2 => "82",
            bid_price_2 => "52",
            bid_quantity_2 => "72",
            bid_previous_change_2 => "92",
            ask_price_3 => "43",
            ask_quantity_3 => "63",
            ask_previous_change_3 => "83",
            bid_price_3 => "53",
            bid_quantity_3 => "73",
            bid_previous_change_3 => "93",
            ask_price_4 => "44",
            ask_quantity_4 => "64",
            ask_previous_change_4 => "84",
            bid_price_4 => "54",
            bid_quantity_4 => "74",
            bid_previous_change_4 => "94",
            ask_price_5 => "45",
            ask_quantity_5 => "65",
            ask_previous_change_5 => "85",
            bid_price_5 => "55",
            bid_quantity_5 => "75",
            bid_previous_change_5 => "95",
            ask_price_6 => "46",
            ask_quantity_6 => "66",
            ask_previous_change_6 => "86",
            bid_price_6 => "56",
            bid_quantity_6 => "76",
            bid_previous_change_6 => "96",
            ask_price_7 => "47",
            ask_quantity_7 => "67",
            ask_previous_change_7 => "87",
            bid_price_7 => "57",
            bid_quantity_7 => "77",
            bid_previous_change_7 => "97",
            ask_price_8 => "48",
            ask_quantity_8 => "68",
            ask_previous_change_8 => "88",
            bid_price_8 => "58",
            bid_quantity_8 => "78",
            bid_previous_change_8 => "98",
            ask_price_9 => "49",
            ask_quantity_9 => "69",
            ask_previous_change_9 => "89",
            bid_price_9 => "59",
            bid_quantity_9 => "79",
            bid_previous_change_9 => "99",
            ask_price_10 => "50",
            ask_quantity_10 => "70",
            ask_previous_change_10 => "90",
            bid_price_10 => "60",
            bid_quantity_10 => "80",
            bid_previous_change_10 => "100",
            total_ask_quantity => "121",
            total_ask_quantity_change => "122",
            total_bid_quantity => "125",
            total_bid_quantity_change => "126",
            $($field=>$fid,)*
        });
    };
}
