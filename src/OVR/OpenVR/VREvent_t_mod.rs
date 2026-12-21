use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VREvent_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VREvent_t", feature = "OVR+OpenVR+VREvent_t")]
    struct VREvent_t {
        fields {
            pub eventType: u32,
            pub trackedDeviceIndex: u32,
            pub eventAgeSeconds: f32,
            pub data: crate::OVR::OpenVR::VREvent_Data_t,
        }
    }
}
