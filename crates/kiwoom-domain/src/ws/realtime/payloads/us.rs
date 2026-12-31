//! 미국 실시간 피드의 FID 값 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

order_book!(
    /// [`FT`](https://openapi.kiwoom.com/guide/apiGuideContents/40/FT) 미국 주식 10단계 호가 실시간 데이터
    UsOrderBookValues {}
);

values!(
    /// [`F4`](https://openapi.kiwoom.com/guide/apiGuideContents/40/F4) 미국 주식 주문 확인 실시간 데이터
    UsOrderConfirmationValues {
        account_number => "9201",
        order_number => "9203",
        instrument_code => "9001",
        order_class => "905",
        sell_buy_class => "907",
        original_order_number => "904",
        order_quantity => "900",
        order_price => "901",
        trade_class => "906",
        order_status => "913",
        order_execution_time => "908",
        order_stop_price => "50810",
        currency_code => "8043",
        reservation_class => "50841",
        financial_country_code => "55190",
        country_name => "1091",
        sell_buy_name => "50072",
        instrument_name => "302",
        trade_class_name => "50073"
    }
);

values!(
    /// [`F5`](https://openapi.kiwoom.com/guide/apiGuideContents/40/F5) 미국 주식 체결 실시간 데이터
    UsExecutionValues {
        country_name => "1091",
        exchange_code => "8046",
        instrument_code => "9001",
        instrument_name => "302",
        original_order_number => "904",
        order_number => "9203",
        order_class => "905",
        sell_buy_class => "907",
        order_execution_time => "908",
        order_status => "913",
        order_quantity => "900",
        order_price => "901",
        unfilled_quantity => "902",
        execution_number => "909",
        execution_price => "910",
        execution_quantity => "911",
        holding_quantity => "930",
        purchase_unit_price => "931",
        daily_sell_quantity => "934",
        daily_buy_quantity => "936",
        previous_sell_quantity => "8004",
        previous_buy_quantity => "8005",
        profit_loss_amount => "8018",
        profit_loss_rate => "8019",
        currency_code => "8043",
        tax => "8075",
        account_number => "9201",
        commission => "13006",
        sell_buy_name => "50072",
        trade_class_name => "50073",
        realized_profit_loss_purchase_amount => "50724",
        fx_realized_profit_loss_purchase_amount => "50725",
        order_stop_price => "50810",
        reservation_class => "50841",
        fx_realized_profit_loss_amount => "50844",
        financial_country_code => "55190"
    }
);

values!(
    /// [`FE`](https://openapi.kiwoom.com/guide/apiGuideContents/40/FE) 미국 주식 체결가 실시간 데이터
    /// 공지 71로 영업일(`50001`)과 정규장 종가·등락(`50900`~`50903`) 추가, 체결일은 `22`
    /// FID `290`은 공지에서 `3`을 주간거래로 추가했으나 표에는 `3`과 `4` 모두 주간거래로 적혀 있어 구분해 보존
    UsTradePriceValues {
        current_price => "10",
        previous_change => "11",
        change_rate => "12",
        cumulative_volume => "13",
        cumulative_trade_amount => "14",
        execution_quantity => "15",
        open_price => "16",
        high_price => "17",
        low_price => "18",
        time => "20",
        execution_date => "22",
        previous_change_sign => "25",
        best_ask => "27",
        best_bid => "28",
        previous_volume_ratio => "30",
        execution_strength => "228",
        session_class => "290",
        execution_time => "51020",
        business_date => "50001",
        regular_close_price => "50900",
        regular_change_sign => "50901",
        regular_change => "50902",
        regular_change_rate => "50903"
    }
);
