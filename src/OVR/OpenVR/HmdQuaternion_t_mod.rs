use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+HmdQuaternion_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "HmdQuaternion_t", feature = "OVR+OpenVR+HmdQuaternion_t")]
    struct HmdQuaternion_t {
        fields {
            pub w: f64,
            pub x: f64,
            pub y: f64,
            pub z: f64,
        }
    }
}
