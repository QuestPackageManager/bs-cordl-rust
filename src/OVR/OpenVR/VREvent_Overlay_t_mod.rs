use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VREvent_Overlay_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VREvent_Overlay_t", feature = "OVR+OpenVR+VREvent_Overlay_t")]
    struct VREvent_Overlay_t {
        fields {
            pub overlayHandle: u64,
            pub devicePath: u64,
        }
    }
}
