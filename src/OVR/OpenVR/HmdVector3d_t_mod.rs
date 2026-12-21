use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+HmdVector3d_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "HmdVector3d_t", feature = "OVR+OpenVR+HmdVector3d_t")]
    struct HmdVector3d_t {
        fields {
            pub v0: f64,
            pub v1: f64,
            pub v2: f64,
        }
    }
}
