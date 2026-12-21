use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VREvent_EditingCameraSurface_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VREvent_EditingCameraSurface_t", feature = "OVR+OpenVR+VREvent_EditingCameraSurface_t")]
    struct VREvent_EditingCameraSurface_t {
        fields {
            pub overlayHandle: u64,
            pub nVisualMode: u32,
        }
    }
}
