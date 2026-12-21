use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Settings+SettingPresets")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "SettingPresets", feature = "BeatSaber+Settings+SettingPresets")]
    class SettingPresets: __il::Il2CppObject {
        methods {
            static fn DefaultAudioSettingsWithLatency(latency: f32) -> crate::BeatSaber::Settings::AudioSettings;
            static fn DefaultControllerSettings() -> crate::BeatSaber::Settings::ControllerSettings;
            static fn DefaultMiscSettings() -> crate::BeatSaber::Settings::MiscSettings;
            static fn DefaultQuestSettings() -> crate::BeatSaber::Settings::QuestSettings;
            static fn DefaultSmoothCameraSettings() -> crate::BeatSaber::Settings::SmoothCameraSettings;
            static fn DefaultWindowSettings() -> crate::BeatSaber::Settings::WindowSettings;
        }
    }
}
