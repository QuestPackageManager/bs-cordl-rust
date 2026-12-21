use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VREvent_Data_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VREvent_Data_t", feature = "OVR+OpenVR+VREvent_Data_t")]
    struct VREvent_Data_t, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<32, u64>,
        }
    }
}
