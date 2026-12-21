use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VRControllerAxis_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VRControllerAxis_t", feature = "OVR+OpenVR+VRControllerAxis_t")]
    struct VRControllerAxis_t {
        fields {
            pub x: f32,
            pub y: f32,
        }
    }
}
