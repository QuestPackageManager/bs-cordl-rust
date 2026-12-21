use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+UserAgeCategory")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "UserAgeCategory")]
    enum UserAgeCategory: i32 {
        Adult = 3i32,
        Child = 1i32,
        Teen = 2i32,
        Unknown = 0i32,
    }
}
