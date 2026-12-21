use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+InputTrackingState")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "InputTrackingState")]
    enum InputTrackingState: u32 {
        Acceleration = 16u32,
        All = 63u32,
        AngularAcceleration = 32u32,
        AngularVelocity = 8u32,
        None = 0u32,
        Position = 1u32,
        Rotation = 2u32,
        Velocity = 4u32,
    }
}
