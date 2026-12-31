//! 여러 API에서 함께 쓰는 날짜, 상품·거래소 구분, 정렬 순서와 Y/N 코드

pub use crate::dates::BrokerDate;

wire_enum!(
    /// 거래 내역을 조회할 상품 범위
    ProductType {
        All => "0",
        DomesticStock => "1",
        Funds => "2",
        OverseasStock => "3",
        FinancialProducts => "4"
    }
);

wire_enum!(
    /// 국내 거래 내역에 포함할 거래소 범위
    DomesticExchange {
        All => "%",
        Krx => "KRX",
        Nxt => "NXT"
    }
);

wire_enum!(
    /// 미국 종목이 속한 거래소
    UsExchange {
        Nasdaq => "ND",
        Nyse => "NY",
        Amex => "NA"
    }
);

wire_enum!(
    /// 거래 내역을 최신순이나 과거순으로 조회하는 정렬 기준
    SortOrder {
        Newest => "1",
        Oldest => "2"
    }
);

wire_enum!(
    /// 요청에서 예·아니요를 구분하는 Y/N 코드
    YesNo {
        Yes => "Y",
        No => "N"
    }
);
