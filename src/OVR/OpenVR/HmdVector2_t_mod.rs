use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+HmdVector2_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "HmdVector2_t", feature = "OVR+OpenVR+HmdVector2_t")]
    struct HmdVector2_t {
        fields {
            pub v0: f32,
            pub v1: f32,
        }
    }
}
