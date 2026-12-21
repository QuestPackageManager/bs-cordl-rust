use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+JointProjectionMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "JointProjectionMode")]
    enum JointProjectionMode: i32 {
        None = 0i32,
        PositionAndRotation = 1i32,
        PositionOnly = 2i32,
    }
}
