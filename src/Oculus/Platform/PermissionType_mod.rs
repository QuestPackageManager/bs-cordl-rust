use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+PermissionType")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "PermissionType")]
    enum PermissionType: i32 {
        Microphone = 1i32,
        Unknown = 0i32,
        WriteExternalStorage = 2i32,
    }
}
