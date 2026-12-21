use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRSettingsError")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRSettingsError")]
    enum EVRSettingsError: i32 {
        IPCFailed = 1i32,
        JsonParseFailed = 4i32,
        None = 0i32,
        ReadFailed = 3i32,
        UnsetSettingHasNoDefault = 5i32,
        WriteFailed = 2i32,
    }
}
