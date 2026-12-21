use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+JointDriveMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "JointDriveMode")]
    enum JointDriveMode: i32 {
        None = 0i32,
        Position = 1i32,
        PositionAndVelocity = 3i32,
        Velocity = 2i32,
    }
}
