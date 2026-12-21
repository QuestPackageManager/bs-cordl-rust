use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VRControllerState_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VRControllerState_t", feature = "OVR+OpenVR+VRControllerState_t")]
    struct VRControllerState_t {
        fields {
            pub unPacketNum: u32,
            pub ulButtonPressed: u64,
            pub ulButtonTouched: u64,
            pub rAxis0: crate::OVR::OpenVR::VRControllerAxis_t,
            pub rAxis1: crate::OVR::OpenVR::VRControllerAxis_t,
            pub rAxis2: crate::OVR::OpenVR::VRControllerAxis_t,
            pub rAxis3: crate::OVR::OpenVR::VRControllerAxis_t,
            pub rAxis4: crate::OVR::OpenVR::VRControllerAxis_t,
        }
    }
}
