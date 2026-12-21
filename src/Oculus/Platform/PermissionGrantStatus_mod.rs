use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+PermissionGrantStatus")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "PermissionGrantStatus")]
    enum PermissionGrantStatus: i32 {
        Blocked = 3i32,
        Denied = 2i32,
        Granted = 1i32,
        Unknown = 0i32,
    }
}
