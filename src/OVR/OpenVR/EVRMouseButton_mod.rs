use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRMouseButton")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRMouseButton")]
    enum EVRMouseButton: i32 {
        Left = 1i32,
        Middle = 4i32,
        Right = 2i32,
    }
}
