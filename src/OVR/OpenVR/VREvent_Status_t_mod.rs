use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VREvent_Status_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VREvent_Status_t", feature = "OVR+OpenVR+VREvent_Status_t")]
    struct VREvent_Status_t {
        fields {
            pub statusState: u32,
        }
    }
}
