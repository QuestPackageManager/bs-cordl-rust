use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+InputDeviceCharacteristics")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "InputDeviceCharacteristics")]
    enum InputDeviceCharacteristics: u32 {
        Camera = 2u32,
        Controller = 64u32,
        EyeTracking = 16u32,
        HandTracking = 8u32,
        HeadMounted = 1u32,
        HeldInHand = 4u32,
        Left = 256u32,
        None = 0u32,
        Right = 512u32,
        Simulated6DOF = 1024u32,
        TrackedDevice = 32u32,
        TrackingReference = 128u32,
    }
}
