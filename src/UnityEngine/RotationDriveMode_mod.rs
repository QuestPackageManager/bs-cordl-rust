use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RotationDriveMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "RotationDriveMode")]
    enum RotationDriveMode: i32 {
        Slerp = 1i32,
        XYAndZ = 0i32,
    }
}
