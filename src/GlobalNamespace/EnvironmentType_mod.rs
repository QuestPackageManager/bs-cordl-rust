use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentType")]
cordl_type! {
    #[il2cpp("", "EnvironmentType")]
    enum EnvironmentType: i32 {
        Circle = 1i32,
        Multiplayer = 2i32,
        Normal = 0i32,
        Tutorial = 3i32,
    }
}
