use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VRTextureWithPose_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VRTextureWithPose_t", feature = "OVR+OpenVR+VRTextureWithPose_t")]
    struct VRTextureWithPose_t {
        fields {
            pub mDeviceToAbsoluteTracking: crate::OVR::OpenVR::HmdMatrix34_t,
        }
    }
}
