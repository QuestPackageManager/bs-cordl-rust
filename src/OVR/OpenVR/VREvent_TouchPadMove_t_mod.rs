use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VREvent_TouchPadMove_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VREvent_TouchPadMove_t", feature = "OVR+OpenVR+VREvent_TouchPadMove_t")]
    struct VREvent_TouchPadMove_t {
        fields {
            pub bFingerDown: bool,
            pub flSecondsFingerDown: f32,
            pub fValueXFirst: f32,
            pub fValueYFirst: f32,
            pub fValueXRaw: f32,
            pub fValueYRaw: f32,
        }
    }
}
