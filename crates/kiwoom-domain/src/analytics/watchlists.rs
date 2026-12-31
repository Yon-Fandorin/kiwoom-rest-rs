//! 국내·미국 관심종목 그룹과 종목 목록 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    ClientError,
    analytics::validation::{field_guard, validate_relations},
};

endpoint!(
    /// [`ka01300`](https://openapi.kiwoom.com/guide/apiGuideContents/18/ka01300) 관심종목 그룹 목록
    Ka01300Request,
    Ka01300Response,
    Ka01300Row,
    "ka01300",
    /// 검사할 입력 필드 없음
    required {},
    optional {},
    scalars { rtcd },
    nofi { gcod, name }
);

endpoint!(
    /// [`ka01301`](https://openapi.kiwoom.com/guide/apiGuideContents/18/ka01301) 관심종목 그룹 상세 정보
    Ka01301Request,
    Ka01301Response,
    Ka01301Row,
    "ka01301",
    /// `arn_grp_id`에 빈 값이나 공백만 입력하거나 3자를 넘으면 거부
    required {
        arn_grp_id: (3, &[], false)
    },
    optional {},
    scalars { rtcd },
    nofj { cod2, bgb, bgb_clr }
);

endpoint!(
    /// [`usa20200`](https://openapi.kiwoom.com/guide/apiGuideContents/42/usa20200) 미국 주식 관심종목 그룹 목록
    Usa20200Request,
    Usa20200Response,
    Usa20200Row,
    "usa20200",
    /// 검사할 입력 필드 없음
    required {},
    optional {},
    scalars { rtcd },
    nofi { gcod, name }
);

endpoint!(
    /// [`usa20201`](https://openapi.kiwoom.com/guide/apiGuideContents/42/usa20201) 미국 주식 관심종목 그룹 상세 정보
    Usa20201Request,
    Usa20201Response,
    Usa20201Row,
    "usa20201",
    /// `arn_grp_id`에 빈 값이나 공백만 입력하거나 3자를 넘으면 거부
    required {},
    optional {
        arn_grp_id: (3, &[], false)
    },
    scalars { rtcd },
    nofj {
        cod2,
        bgb,
        bgb_clr,
        stex_tp
    }
);
