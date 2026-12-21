use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VREvent_Property_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VREvent_Property_t", feature = "OVR+OpenVR+VREvent_Property_t")]
    struct VREvent_Property_t {
        fields {
            pub container: u64,
            pub prop: crate::OVR::OpenVR::ETrackedDeviceProperty,
        }
    }
}
