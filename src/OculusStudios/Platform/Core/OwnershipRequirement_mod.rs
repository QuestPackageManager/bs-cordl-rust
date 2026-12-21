use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+OwnershipRequirement")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "OwnershipRequirement")]
    enum OwnershipRequirement: i32 {
        AllChildren = 2i32,
        AnyChildren = 1i32,
        _cordl_Self = 0i32,
    }
}
