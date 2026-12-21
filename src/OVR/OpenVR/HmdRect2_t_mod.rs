use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+HmdRect2_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "HmdRect2_t", feature = "OVR+OpenVR+HmdRect2_t")]
    struct HmdRect2_t {
        fields {
            pub vTopLeft: crate::OVR::OpenVR::HmdVector2_t,
            pub vBottomRight: crate::OVR::OpenVR::HmdVector2_t,
        }
    }
}
