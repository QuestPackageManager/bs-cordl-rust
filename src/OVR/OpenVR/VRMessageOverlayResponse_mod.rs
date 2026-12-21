use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VRMessageOverlayResponse")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VRMessageOverlayResponse")]
    enum VRMessageOverlayResponse: i32 {
        ApplicationQuit = 6i32,
        ButtonPress_0 = 0i32,
        ButtonPress_1 = 1i32,
        ButtonPress_2 = 2i32,
        ButtonPress_3 = 3i32,
        CouldntFindOrCreateClientOverlay = 5i32,
        CouldntFindSystemOverlay = 4i32,
    }
}
