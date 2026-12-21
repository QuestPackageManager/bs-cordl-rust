use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+GlobalSafetyChecksSettingKind")]
cordl_type! {
    #[il2cpp("Unity.Burst", "GlobalSafetyChecksSettingKind")]
    enum GlobalSafetyChecksSettingKind: i32 {
        ForceOn = 2i32,
        Off = 0i32,
        On = 1i32,
    }
}
