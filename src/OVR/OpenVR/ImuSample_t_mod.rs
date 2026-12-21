use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+ImuSample_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "ImuSample_t", feature = "OVR+OpenVR+ImuSample_t")]
    struct ImuSample_t {
        fields {
            pub fSampleTime: f64,
            pub vAccel: crate::OVR::OpenVR::HmdVector3d_t,
            pub vGyro: crate::OVR::OpenVR::HmdVector3d_t,
            pub unOffScaleFlags: u32,
        }
    }
}
