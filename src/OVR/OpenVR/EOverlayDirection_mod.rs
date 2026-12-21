use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EOverlayDirection")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EOverlayDirection")]
    enum EOverlayDirection: i32 {
        Count = 4i32,
        Down = 1i32,
        Left = 2i32,
        Right = 3i32,
        Up = 0i32,
    }
}
