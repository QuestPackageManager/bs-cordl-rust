use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentIdFilter")]
cordl_type! {
    #[il2cpp("", "EnvironmentIdFilter")]
    enum EnvironmentIdFilter: i32 {
        ExcludeMultiplayer = 2i32,
        ExcludeTutorial = 1i32,
        None = 0i32,
    }
}
