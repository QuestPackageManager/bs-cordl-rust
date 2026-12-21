use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VREvent_Reserved_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VREvent_Reserved_t", feature = "OVR+OpenVR+VREvent_Reserved_t")]
    struct VREvent_Reserved_t {
        fields {
            pub reserved0: u64,
            pub reserved1: u64,
            pub reserved2: u64,
            pub reserved3: u64,
        }
    }
}
