use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+HmdQuaternionf_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "HmdQuaternionf_t", feature = "OVR+OpenVR+HmdQuaternionf_t")]
    struct HmdQuaternionf_t {
        fields {
            pub w: f32,
            pub x: f32,
            pub y: f32,
            pub z: f32,
        }
    }
}
