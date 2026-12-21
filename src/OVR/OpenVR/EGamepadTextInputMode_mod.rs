use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EGamepadTextInputMode")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EGamepadTextInputMode")]
    enum EGamepadTextInputMode: i32 {
        k_EGamepadTextInputModeNormal = 0i32,
        k_EGamepadTextInputModePassword = 1i32,
        k_EGamepadTextInputModeSubmit = 2i32,
    }
}
