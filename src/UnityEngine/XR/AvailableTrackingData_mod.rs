use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+AvailableTrackingData")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "AvailableTrackingData")]
    enum AvailableTrackingData: i32 {
        AccelerationAvailable = 16i32,
        AngularAccelerationAvailable = 32i32,
        AngularVelocityAvailable = 8i32,
        None = 0i32,
        PositionAvailable = 1i32,
        RotationAvailable = 2i32,
        VelocityAvailable = 4i32,
    }
}
