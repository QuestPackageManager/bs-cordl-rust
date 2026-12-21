use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VROverlayIntersectionParams_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VROverlayIntersectionParams_t", feature = "OVR+OpenVR+VROverlayIntersectionParams_t")]
    struct VROverlayIntersectionParams_t {
        fields {
            pub vSource: crate::OVR::OpenVR::HmdVector3_t,
            pub vDirection: crate::OVR::OpenVR::HmdVector3_t,
            pub eOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin,
        }
    }
}
