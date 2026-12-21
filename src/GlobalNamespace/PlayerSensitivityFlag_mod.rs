use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerSensitivityFlag")]
cordl_type! {
    #[il2cpp("", "PlayerSensitivityFlag")]
    enum PlayerSensitivityFlag: i32 {
        Explicit = 3i32,
        Safe = 1i32,
        Themes = 2i32,
        Unknown = 0i32,
    }
}
