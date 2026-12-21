use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VREvent_Process_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VREvent_Process_t", feature = "OVR+OpenVR+VREvent_Process_t")]
    struct VREvent_Process_t {
        fields {
            pub pid: u32,
            pub oldPid: u32,
            pub bForced: bool,
        }
    }
}
