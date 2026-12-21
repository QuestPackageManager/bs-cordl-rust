use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ArticulationDriveType")]
cordl_type! {
    #[il2cpp("UnityEngine", "ArticulationDriveType")]
    enum ArticulationDriveType: i32 {
        Acceleration = 1i32,
        Force = 0i32,
        Target = 2i32,
        Velocity = 3i32,
    }
}
