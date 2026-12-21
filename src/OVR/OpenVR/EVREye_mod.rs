use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVREye")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVREye")]
    enum EVREye: i32 {
        Eye_Left = 0i32,
        Eye_Right = 1i32,
    }
}
