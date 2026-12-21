use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayServerMode")]
cordl_type! {
    #[il2cpp("", "GameplayServerMode")]
    enum GameplayServerMode: i32 {
        Countdown = 0i32,
        Managed = 1i32,
        QuickStartOneSong = 2i32,
    }
}
