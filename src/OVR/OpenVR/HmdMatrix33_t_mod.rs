use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+HmdMatrix33_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "HmdMatrix33_t", feature = "OVR+OpenVR+HmdMatrix33_t")]
    struct HmdMatrix33_t {
        fields {
            pub m0: f32,
            pub m1: f32,
            pub m2: f32,
            pub m3: f32,
            pub m4: f32,
            pub m5: f32,
            pub m6: f32,
            pub m7: f32,
            pub m8: f32,
        }
    }
}
