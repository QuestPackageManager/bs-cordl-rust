use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VROverlayIntersectionResults_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VROverlayIntersectionResults_t", feature = "OVR+OpenVR+VROverlayIntersectionResults_t")]
    struct VROverlayIntersectionResults_t {
        fields {
            pub vPoint: crate::OVR::OpenVR::HmdVector3_t,
            pub vNormal: crate::OVR::OpenVR::HmdVector3_t,
            pub vUVs: crate::OVR::OpenVR::HmdVector2_t,
            pub fDistance: f32,
        }
    }
}
