use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VREvent_ApplicationLaunch_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VREvent_ApplicationLaunch_t", feature = "OVR+OpenVR+VREvent_ApplicationLaunch_t")]
    struct VREvent_ApplicationLaunch_t {
        fields {
            pub pid: u32,
            pub unArgsHandle: u32,
        }
    }
}
