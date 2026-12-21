use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Permissions+PermissionState")]
cordl_type! {
    #[il2cpp("System.Security.Permissions", "PermissionState")]
    enum PermissionState: i32 {
        None = 0i32,
        Unrestricted = 1i32,
    }
}
