use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VREvent_Mouse_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VREvent_Mouse_t", feature = "OVR+OpenVR+VREvent_Mouse_t")]
    struct VREvent_Mouse_t {
        fields {
            pub x: f32,
            pub y: f32,
            pub button: u32,
        }
    }
}
