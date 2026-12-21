use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+TrackedDevicePose_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "TrackedDevicePose_t", feature = "OVR+OpenVR+TrackedDevicePose_t")]
    struct TrackedDevicePose_t {
        fields {
            pub mDeviceToAbsoluteTracking: crate::OVR::OpenVR::HmdMatrix34_t,
            pub vVelocity: crate::OVR::OpenVR::HmdVector3_t,
            pub vAngularVelocity: crate::OVR::OpenVR::HmdVector3_t,
            pub eTrackingResult: crate::OVR::OpenVR::ETrackingResult,
            pub bPoseIsValid: bool,
            pub bDeviceIsConnected: bool,
        }
    }
}
