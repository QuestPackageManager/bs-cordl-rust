use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VREvent_Chaperone_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VREvent_Chaperone_t", feature = "OVR+OpenVR+VREvent_Chaperone_t")]
    struct VREvent_Chaperone_t {
        fields {
            pub m_nPreviousUniverse: u64,
            pub m_nCurrentUniverse: u64,
        }
    }
}
