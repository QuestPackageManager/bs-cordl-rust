use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_XRSystemEventType")]
cordl_type! {
    #[il2cpp("", "XRSystemEventType")]
    enum XRSystemEventType: i32 {
        ControllersDidChangeReference = 6i32,
        ControllersDidDisconnect = 7i32,
        HmdMounted = 5i32,
        HmdUnmounted = 4i32,
        InputFocusAcquired = 1i32,
        InputFocusLost = 0i32,
        VRFocusAcquired = 3i32,
        VRFocusLost = 2i32,
    }
}
