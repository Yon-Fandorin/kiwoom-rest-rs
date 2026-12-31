//! 국내 실시간 피드의 FID 값 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

values!(
    /// [`00`](https://openapi.kiwoom.com/guide/apiGuideContents/14/00) 국내 주문·체결 실시간 데이터
    DomesticOrderValues {
        account_number => "9201",
        order_number => "9203",
        manager_id => "9205",
        instrument_code => "9001",
        order_business_class => "912",
        order_status => "913",
        instrument_name => "302",
        order_quantity => "900",
        order_price => "901",
        unfilled_quantity => "902",
        cumulative_execution_amount => "903",
        original_order_number => "904",
        order_class => "905",
        trade_class => "906",
        sell_buy_class => "907",
        order_execution_time => "908",
        execution_number => "909",
        execution_price => "910",
        execution_quantity => "911",
        current_price => "10",
        best_ask => "27",
        best_bid => "28",
        unit_execution_price => "914",
        unit_execution_quantity => "915",
        commission => "938",
        trade_tax => "939",
        rejection_reason => "919",
        screen_number => "920",
        terminal_number => "921",
        credit_class => "922",
        loan_date => "923",
        exchange_class => "2134",
        exchange_name => "2135",
        sor_flag => "2136"
    }
);

values!(
    /// [`04`](https://openapi.kiwoom.com/guide/apiGuideContents/14/04) 국내 잔고 실시간 데이터
    DomesticBalanceValues {
        account_number => "9201",
        instrument_code => "9001",
        credit_class => "917",
        loan_date => "916",
        instrument_name => "302",
        current_price => "10",
        holding_quantity => "930",
        purchase_unit_price => "931",
        daily_cumulative_purchase_amount => "932",
        order_available_quantity => "933",
        daily_net_purchase_quantity => "945",
        sell_buy_class => "946",
        daily_total_sale_profit_loss => "950",
        extra_item_951 => "951",
        best_ask => "27",
        best_bid => "28",
        base_price => "307",
        realized_profit_loss_rate => "8019",
        credit_amount => "957",
        credit_interest => "958",
        maturity_date => "918",
        daily_cash_realized_profit_loss => "990",
        daily_cash_realized_profit_loss_rate => "991",
        daily_credit_realized_profit_loss => "992",
        daily_credit_realized_profit_loss_rate => "993",
        collateral_loan_quantity => "959",
        extra_item_924 => "924"
    }
);

values!(
    /// [`0A`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0A) 주식 기세 실시간 데이터
    StockQuoteValues {
        current_price => "10",
        previous_change => "11",
        change_rate => "12",
        best_ask => "27",
        best_bid => "28",
        cumulative_volume => "13",
        cumulative_trade_amount => "14",
        open_price => "16",
        high_price => "17",
        low_price => "18",
        previous_change_sign => "25",
        previous_volume_change => "26",
        trade_amount_change => "29",
        previous_volume_ratio => "30",
        turnover_rate => "31",
        trade_cost => "32",
        market_cap_hundred_million => "311",
        upper_limit_time => "567",
        lower_limit_time => "568"
    }
);

values!(
    /// [`0B`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0B) 주식 체결 실시간 데이터
    StockExecutionValues {
        execution_time => "20",
        current_price => "10",
        previous_change => "11",
        change_rate => "12",
        best_ask => "27",
        best_bid => "28",
        signed_execution_quantity => "15",
        cumulative_volume => "13",
        cumulative_trade_amount => "14",
        open_price => "16",
        high_price => "17",
        low_price => "18",
        previous_change_sign => "25",
        previous_volume_change => "26",
        trade_amount_change => "29",
        previous_volume_ratio => "30",
        turnover_rate => "31",
        trade_cost => "32",
        execution_strength => "228",
        market_cap_hundred_million => "311",
        session_class => "290",
        ko_proximity => "691",
        upper_limit_time => "567",
        lower_limit_time => "568",
        previous_same_time_volume_ratio => "851",
        open_time => "1890",
        high_time => "1891",
        low_time => "1892",
        sell_execution_quantity => "1030",
        buy_execution_quantity => "1031",
        buy_ratio => "1032",
        sell_execution_count => "1071",
        buy_execution_count => "1072",
        instant_trade_amount => "1313",
        single_sell_execution_quantity => "1315",
        single_buy_execution_quantity => "1316",
        net_buy_execution_quantity => "1314",
        cfd_margin => "1497",
        maintenance_margin => "1498",
        daily_average_trade_price => "620",
        cfd_trade_cost => "732",
        stock_loan_trade_cost => "852",
        exchange_class => "9081"
    }
);

values!(
    /// [`0C`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0C) 주식 우선호가 실시간 데이터
    BestQuoteValues {
        best_ask => "27",
        best_bid => "28"
    }
);

order_book!(
    /// [`0D`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0D) 주식 호가 잔량 실시간 데이터
    DomesticOrderBookValues {
        expected_execution_price_23 => "23",
        expected_execution_quantity_24 => "24",
        net_buy_quantity => "128",
        buy_ratio => "129",
        net_sell_quantity => "138",
        sell_ratio => "139",
        expected_previous_close_change => "200",
        expected_previous_close_change_rate => "201",
        expected_previous_close_change_sign => "238",
        expected_execution_price_291 => "291",
        expected_execution_quantity_292 => "292",
        expected_previous_change_sign => "293",
        expected_previous_change => "294",
        expected_previous_change_rate => "295",
        krx_ask_quantity_1 => "6044",
        krx_ask_quantity_2 => "6045",
        krx_ask_quantity_3 => "6046",
        krx_ask_quantity_4 => "6047",
        krx_ask_quantity_5 => "6048",
        krx_ask_quantity_6 => "6049",
        krx_ask_quantity_7 => "6050",
        krx_ask_quantity_8 => "6051",
        krx_ask_quantity_9 => "6052",
        krx_ask_quantity_10 => "6053",
        krx_bid_quantity_1 => "6054",
        krx_bid_quantity_2 => "6055",
        krx_bid_quantity_3 => "6056",
        krx_bid_quantity_4 => "6057",
        krx_bid_quantity_5 => "6058",
        krx_bid_quantity_6 => "6059",
        krx_bid_quantity_7 => "6060",
        krx_bid_quantity_8 => "6061",
        krx_bid_quantity_9 => "6062",
        krx_bid_quantity_10 => "6063",
        krx_total_ask_quantity => "6064",
        krx_total_bid_quantity => "6065",
        nxt_ask_quantity_1 => "6066",
        nxt_ask_quantity_2 => "6067",
        nxt_ask_quantity_3 => "6068",
        nxt_ask_quantity_4 => "6069",
        nxt_ask_quantity_5 => "6070",
        nxt_ask_quantity_6 => "6071",
        nxt_ask_quantity_7 => "6072",
        nxt_ask_quantity_8 => "6073",
        nxt_ask_quantity_9 => "6074",
        nxt_ask_quantity_10 => "6075",
        nxt_bid_quantity_1 => "6076",
        nxt_bid_quantity_2 => "6077",
        nxt_bid_quantity_3 => "6078",
        nxt_bid_quantity_4 => "6079",
        nxt_bid_quantity_5 => "6080",
        nxt_bid_quantity_6 => "6081",
        nxt_bid_quantity_7 => "6082",
        nxt_bid_quantity_8 => "6083",
        nxt_bid_quantity_9 => "6084",
        nxt_bid_quantity_10 => "6085",
        nxt_total_ask_quantity => "6086",
        nxt_total_bid_quantity => "6087",
        krx_midpoint_ask_quantity_change => "6100",
        krx_midpoint_ask_quantity => "6101",
        krx_midpoint_price => "6102",
        krx_midpoint_bid_quantity => "6103",
        krx_midpoint_bid_quantity_change => "6104",
        nxt_midpoint_ask_quantity_change => "6105",
        nxt_midpoint_ask_quantity => "6106",
        nxt_midpoint_price => "6107",
        nxt_midpoint_bid_quantity => "6108",
        nxt_midpoint_bid_quantity_change => "6109",
        krx_midpoint_change => "6110",
        krx_midpoint_change_sign => "6111",
        krx_midpoint_change_rate => "6112",
        nxt_midpoint_change => "6113",
        nxt_midpoint_change_sign => "6114",
        nxt_midpoint_change_rate => "6115"
    }
);

values!(
    /// [`0E`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0E) 주식 시간외 호가 실시간 데이터
    AfterHoursQuoteValues {
        quote_time => "21",
        total_ask_quantity => "131",
        total_ask_quantity_change => "132",
        total_bid_quantity => "135",
        total_bid_quantity_change => "136"
    }
);

values!(
    /// [`0F`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0F) 당일 주식 거래원 실시간 데이터
    StockBrokerValues {
        sell_broker_name_1 => "141",
        sell_broker_quantity_1 => "161",
        sell_broker_quantity_change_1 => "166",
        sell_broker_code_1 => "146",
        sell_broker_color_1 => "271",
        buy_broker_name_1 => "151",
        buy_broker_quantity_1 => "171",
        buy_broker_quantity_change_1 => "176",
        buy_broker_code_1 => "156",
        buy_broker_color_1 => "281",
        sell_broker_name_2 => "142",
        sell_broker_quantity_2 => "162",
        sell_broker_quantity_change_2 => "167",
        sell_broker_code_2 => "147",
        sell_broker_color_2 => "272",
        buy_broker_name_2 => "152",
        buy_broker_quantity_2 => "172",
        buy_broker_quantity_change_2 => "177",
        buy_broker_code_2 => "157",
        buy_broker_color_2 => "282",
        sell_broker_name_3 => "143",
        sell_broker_quantity_3 => "163",
        sell_broker_quantity_change_3 => "168",
        sell_broker_code_3 => "148",
        sell_broker_color_3 => "273",
        buy_broker_name_3 => "153",
        buy_broker_quantity_3 => "173",
        buy_broker_quantity_change_3 => "178",
        buy_broker_code_3 => "158",
        buy_broker_color_3 => "283",
        sell_broker_name_4 => "144",
        sell_broker_quantity_4 => "164",
        sell_broker_quantity_change_4 => "169",
        sell_broker_code_4 => "149",
        sell_broker_color_4 => "274",
        buy_broker_name_4 => "154",
        buy_broker_quantity_4 => "174",
        buy_broker_quantity_change_4 => "179",
        buy_broker_code_4 => "159",
        buy_broker_color_4 => "284",
        sell_broker_name_5 => "145",
        sell_broker_quantity_5 => "165",
        sell_broker_quantity_change_5 => "170",
        sell_broker_code_5 => "150",
        sell_broker_color_5 => "275",
        buy_broker_name_5 => "155",
        buy_broker_quantity_5 => "175",
        buy_broker_quantity_change_5 => "180",
        buy_broker_code_5 => "160",
        buy_broker_color_5 => "285",
        foreign_estimated_sell_quantity => "261",
        foreign_estimated_sell_quantity_change => "262",
        foreign_estimated_buy_quantity => "263",
        foreign_estimated_buy_quantity_change => "264",
        foreign_estimated_net_buy_quantity => "267",
        foreign_estimated_net_buy_quantity_change => "268",
        exchange_class => "337"
    }
);

values!(
    /// [`0G`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0G) ETF 순자산가치 실시간 데이터
    EtfNavValues {
        nav => "36",
        nav_previous_change => "37",
        nav_change_rate => "38",
        tracking_error_rate => "39",
        execution_time => "20",
        current_price => "10",
        previous_change => "11",
        change_rate => "12",
        cumulative_volume => "13",
        previous_change_sign => "25",
        nav_index_disparity_rate => "265",
        nav_etf_disparity_rate => "266"
    }
);

values!(
    /// [`0H`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0H) 주식 예상 체결 실시간 데이터
    ExpectedExecutionValues {
        execution_time => "20",
        current_price => "10",
        previous_change => "11",
        change_rate => "12",
        signed_execution_quantity => "15",
        cumulative_volume => "13",
        previous_change_sign => "25"
    }
);

values!(
    /// [`0I`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0I) 국제 금 환산 가격 실시간 데이터
    InternationalGoldValues {
        current_price => "10",
        previous_change_sign => "25",
        previous_change => "11",
        change_rate => "12"
    }
);

values!(
    /// [`0J`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0J) 업종 지수 실시간 데이터
    IndustryIndexValues {
        execution_time => "20",
        current_price => "10",
        previous_change => "11",
        change_rate => "12",
        signed_execution_quantity => "15",
        cumulative_volume => "13",
        cumulative_trade_amount => "14",
        open_price => "16",
        high_price => "17",
        low_price => "18",
        previous_change_sign => "25",
        previous_volume_change => "26"
    }
);

values!(
    /// [`0U`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0U) 업종 등락 실시간 데이터
    IndustryChangeValues {
        execution_time => "20",
        rising_instrument_count => "252",
        upper_limit_instrument_count => "251",
        unchanged_instrument_count => "253",
        falling_instrument_count => "255",
        lower_limit_instrument_count => "254",
        cumulative_volume => "13",
        cumulative_trade_amount => "14",
        current_price => "10",
        previous_change => "11",
        change_rate => "12",
        traded_instrument_count => "256",
        traded_instrument_ratio => "257",
        previous_change_sign => "25"
    }
);

values!(
    /// [`0g`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0g) 주식 종목 정보 실시간 데이터
    StockInformationValues {
        arbitrary_extension => "297",
        pre_open_arbitrary_extension => "592",
        post_close_arbitrary_extension => "593",
        upper_limit_price => "305",
        lower_limit_price => "306",
        base_price => "307",
        early_termination_elw => "689",
        currency_unit => "594",
        margin_rate_display => "382",
        instrument_information => "370"
    }
);

values!(
    /// [`0m`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0m) ELW 이론가 실시간 데이터
    ElwTheoreticalValues {
        execution_time => "20",
        current_price => "10",
        theoretical_price => "670",
        implied_volatility => "671",
        delta => "672",
        gamma => "673",
        theta => "674",
        vega => "675",
        rho => "676",
        lp_quote_implied_volatility => "706"
    }
);

values!(
    /// [`0s`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0s) 장 시작 시간 실시간 데이터
    MarketTimeValues {
        market_operation_class => "215",
        execution_time => "20",
        expected_open_remaining_time => "214"
    }
);

values!(
    /// [`0u`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0u) ELW 지표 실시간 데이터
    ElwIndicatorValues {
        execution_time => "20",
        parity => "666",
        premium => "1211",
        gearing_ratio => "667",
        break_even_rate => "668",
        capital_support_point => "669"
    }
);

values!(
    /// [`0w`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0w) 종목별 프로그램 매매 실시간 데이터
    ProgramTradingValues {
        execution_time => "20",
        current_price => "10",
        previous_change_sign => "25",
        previous_change => "11",
        change_rate => "12",
        cumulative_volume => "13",
        sell_quantity => "202",
        sell_amount => "204",
        buy_quantity => "206",
        buy_amount => "208",
        net_buy_quantity => "210",
        net_buy_quantity_change => "211",
        net_buy_amount => "212",
        net_buy_amount_change => "213"
    }
);

values!(
    /// [`1h`](https://openapi.kiwoom.com/guide/apiGuideContents/14/1h) 변동성 완화장치 발동·해제 실시간 데이터
    VolatilityInterruptionValues {
        instrument_code => "9001",
        instrument_name => "302",
        cumulative_volume => "13",
        cumulative_trade_amount => "14",
        activation_class => "9068",
        market_class => "9008",
        pre_open_class => "9075",
        activation_price => "1221",
        activation_time => "1223",
        release_time => "1224",
        application_class => "1225",
        static_base_price => "1236",
        dynamic_base_price => "1237",
        static_disparity_rate => "1238",
        dynamic_disparity_rate => "1239",
        activation_price_change_rate => "1489",
        activation_count => "1490",
        activation_direction => "9069",
        extra_item_1279 => "1279"
    }
);
