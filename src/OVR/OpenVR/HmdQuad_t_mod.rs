use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+HmdQuad_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "HmdQuad_t", feature = "OVR+OpenVR+HmdQuad_t")]
    struct HmdQuad_t {
        fields {
            pub vCorners0: crate::OVR::OpenVR::HmdVector3_t,
            pub vCorners1: crate::OVR::OpenVR::HmdVector3_t,
            pub vCorners2: crate::OVR::OpenVR::HmdVector3_t,
            pub vCorners3: crate::OVR::OpenVR::HmdVector3_t,
        }
    }
}
