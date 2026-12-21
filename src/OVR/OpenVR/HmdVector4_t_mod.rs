use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+HmdVector4_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "HmdVector4_t", feature = "OVR+OpenVR+HmdVector4_t")]
    struct HmdVector4_t {
        fields {
            pub v0: f32,
            pub v1: f32,
            pub v2: f32,
            pub v3: f32,
        }
    }
}
