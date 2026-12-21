use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VRTextureBounds_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VRTextureBounds_t", feature = "OVR+OpenVR+VRTextureBounds_t")]
    struct VRTextureBounds_t {
        fields {
            pub uMin: f32,
            pub vMin: f32,
            pub uMax: f32,
            pub vMax: f32,
        }
    }
}
