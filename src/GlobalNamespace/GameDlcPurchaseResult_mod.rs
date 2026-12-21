use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameDlcPurchaseResult")]
cordl_type! {
    #[il2cpp("", "GameDlcPurchaseResult")]
    enum GameDlcPurchaseResult: i32 {
        Failed = 2i32,
        NotPurchased = 1i32,
        Purchased = 0i32,
    }
}
