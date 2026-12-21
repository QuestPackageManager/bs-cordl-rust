use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+SpatialAnchorPose_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "SpatialAnchorPose_t", feature = "OVR+OpenVR+SpatialAnchorPose_t")]
    struct SpatialAnchorPose_t {
        fields {
            pub mAnchorToAbsoluteTracking: crate::OVR::OpenVR::HmdMatrix34_t,
        }
    }
}
