use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayServerControlSettings")]
cordl_type! {
    #[il2cpp("", "GameplayServerControlSettings")]
    enum GameplayServerControlSettings: i32 {
        All = 3i32,
        AllowModifierSelection = 1i32,
        AllowSpectate = 2i32,
        None = 0i32,
    }
}
