use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AudioSettingsDspTimeProvider")]
cordl_type! {
    #[il2cpp("", "AudioSettingsDspTimeProvider", feature = "AudioSettingsDspTimeProvider")]
    class AudioSettingsDspTimeProvider: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IDspTimeProvider,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_dspTime() -> f64;
        }
    }
}
