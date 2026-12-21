use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IDType")]
cordl_type! {
    #[il2cpp("", "IDType")]
    enum IDType: i32 {
        GAME_SPECIFIC_ID = 3i32,
        GAME_SPECIFIC_RID = 1i32,
        NO_ID_NEEDED = 0i32,
        OCULUS_PLATFORM = 2i32,
        PLATFORM_ACCOUNT_ID = 4i32,
    }
}
