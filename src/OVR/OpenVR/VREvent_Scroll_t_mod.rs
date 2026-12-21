use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VREvent_Scroll_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VREvent_Scroll_t", feature = "OVR+OpenVR+VREvent_Scroll_t")]
    struct VREvent_Scroll_t {
        fields {
            pub xdelta: f32,
            pub ydelta: f32,
            pub repeatCount: u32,
        }
    }
}
