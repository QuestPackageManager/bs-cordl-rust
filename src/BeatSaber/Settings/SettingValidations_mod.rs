use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Settings+SettingValidations")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "SettingValidations", feature = "BeatSaber+Settings+SettingValidations")]
    class SettingValidations: __il::Il2CppObject {
        methods {
            static fn AdjustAudioSettings(settings: __il::ByRefMut<crate::BeatSaber::Settings::AudioSettings>, presetLatency: f32);
            static fn AdjustControllerSettings(settings: __il::ByRefMut<crate::BeatSaber::Settings::ControllerSettings>);
            static fn AdjustQuest1(settings: __il::ByRefMut<crate::BeatSaber::Settings::Settings>);
            static fn AdjustQuest2(settings: __il::ByRefMut<crate::BeatSaber::Settings::Settings>);
            static fn AdjustQuest3(settings: __il::ByRefMut<crate::BeatSaber::Settings::Settings>);
            static fn AdjustQuestPro(settings: __il::ByRefMut<crate::BeatSaber::Settings::Settings>);
            static fn AdjustRoomSettings(settings: __il::ByRefMut<crate::BeatSaber::Settings::RoomSettings>);
            static fn AdjustSettings(settings: __il::ByRefMut<crate::BeatSaber::Settings::Settings>, presetLatency: f32);
            static fn AdjustSmoothCameraSettings(settings: __il::ByRefMut<crate::BeatSaber::Settings::SmoothCameraSettings>);
            static fn AdjustStandalone(settings: __il::ByRefMut<crate::BeatSaber::Settings::Settings>, forceApplyQualityAll: bool);
            static fn AdjustStandaloneMobileGPU(settings: __il::ByRefMut<crate::BeatSaber::Settings::Settings>);
            static fn Clamp(value: crate::Unity::Mathematics::float3, min: f32, max: f32) -> crate::Unity::Mathematics::float3;
            static fn Pick(value: i32, min: i32, max: i32) -> i32;
            static fn Wrap_f32_1(value: f32, min: f32, max: f32) -> f32 = "Wrap";
            static fn Wrap_float3_0(value: crate::Unity::Mathematics::float3, min: f32, max: f32) -> crate::Unity::Mathematics::float3 = "Wrap";
        }
    }
}
