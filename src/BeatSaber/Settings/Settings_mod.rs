use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Settings+Settings")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "Settings", feature = "BeatSaber+Settings+Settings")]
    struct Settings {
        fields {
            pub room: crate::BeatSaber::Settings::RoomSettings,
            pub controller: crate::BeatSaber::Settings::ControllerSettings,
            pub smoothCamera: crate::BeatSaber::Settings::SmoothCameraSettings,
            pub audio: crate::BeatSaber::Settings::AudioSettings,
            pub misc: crate::BeatSaber::Settings::MiscSettings,
            pub quality: crate::BeatSaber::Settings::QualitySettings,
            pub quest: crate::BeatSaber::Settings::QuestSettings,
            pub window: crate::BeatSaber::Settings::WindowSettings,
            pub customServer: crate::BeatSaber::Settings::CustomServerSettings,
            pub performanceTools: crate::BeatSaber::Settings::PerformanceToolSettings,
            pub debug: crate::BeatSaber::Settings::DebugSettings,
        }
    }
}
