use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+HmdVector3_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "HmdVector3_t", feature = "OVR+OpenVR+HmdVector3_t")]
    struct HmdVector3_t {
        fields {
            pub v0: f32,
            pub v1: f32,
            pub v2: f32,
        }
    }
}
