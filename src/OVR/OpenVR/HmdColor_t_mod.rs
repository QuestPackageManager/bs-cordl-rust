use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+HmdColor_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "HmdColor_t", feature = "OVR+OpenVR+HmdColor_t")]
    struct HmdColor_t {
        fields {
            pub r: f32,
            pub g: f32,
            pub b: f32,
            pub a: f32,
        }
    }
}
