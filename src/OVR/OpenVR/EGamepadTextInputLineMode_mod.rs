use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EGamepadTextInputLineMode")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EGamepadTextInputLineMode")]
    enum EGamepadTextInputLineMode: i32 {
        k_EGamepadTextInputLineModeMultipleLines = 1i32,
        k_EGamepadTextInputLineModeSingleLine = 0i32,
    }
}
