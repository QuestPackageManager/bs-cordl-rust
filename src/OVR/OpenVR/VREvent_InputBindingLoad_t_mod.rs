use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VREvent_InputBindingLoad_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VREvent_InputBindingLoad_t", feature = "OVR+OpenVR+VREvent_InputBindingLoad_t")]
    struct VREvent_InputBindingLoad_t {
        fields {
            pub ulAppContainer: u64,
            pub pathMessage: u64,
            pub pathUrl: u64,
            pub pathControllerType: u64,
        }
    }
}
