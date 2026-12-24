use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SettingsManager")]
cordl_type! {
    #[il2cpp("", "SettingsManager", feature = "SettingsManager")]
    class SettingsManager: __il::Il2CppObject {
        fields {
            pub settings: crate::BeatSaber::Settings::Settings,
        }
        methods {
            static fn AdjustPlatformSettings(settings: __il::ByRefMut<crate::BeatSaber::Settings::Settings>, platform: crate::GlobalNamespace::HardwareCategory);
            static fn CreateInstanceWithCurrentPlatformPreset() -> __il::Gc<crate::GlobalNamespace::SettingsManager>;
            static fn CreateUninitialized() -> __il::Gc<crate::GlobalNamespace::SettingsManager>;
            static fn GetCurrentPlatformPreset() -> crate::BeatSaber::Settings::Settings as __il::ByRefMut<crate::BeatSaber::Settings::Settings>;
            static fn GetPlatformPreset(platform: crate::GlobalNamespace::HardwareCategory) -> crate::BeatSaber::Settings::Settings as __il::ByRefMut<crate::BeatSaber::Settings::Settings>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
