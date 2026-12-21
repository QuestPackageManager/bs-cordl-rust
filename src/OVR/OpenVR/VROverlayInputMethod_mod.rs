use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VROverlayInputMethod")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VROverlayInputMethod")]
    enum VROverlayInputMethod: i32 {
        DualAnalog = 2i32,
        Mouse = 1i32,
        None = 0i32,
    }
}
