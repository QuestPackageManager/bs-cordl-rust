use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Settings+QualitySettings")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "QualitySettings", feature = "BeatSaber+Settings+QualitySettings")]
    struct QualitySettings {
        fields {
            pub renderViewportScale: f32,
            pub vrResolutionScale: f32,
            pub menuVRResolutionScaleMultiplier: f32,
            pub antiAliasingLevel: i32,
            pub targetFramerate: i32,
            pub vSyncCount: i32,
            pub maxQueuedFrames: i32,
            pub mainEffect: crate::BeatSaber::Settings::QualitySettings_MainEffectOption,
            pub bloom: crate::BeatSaber::Settings::QualitySettings_BloomQuality,
            pub mirror: crate::BeatSaber::Settings::QualitySettings_MirrorQuality,
            pub obstacles: crate::BeatSaber::Settings::QualitySettings_ObstacleQuality,
            pub screenDisplacementEffects: bool,
            pub smokeGraphics: bool,
            pub burnMarkTrails: bool,
            pub maxShockwaveParticles: i32,
            pub maxNumberOfCutSoundEffects: i32,
        }
        types {
            #[cfg(feature = "BeatSaber+Settings+QualitySettings+BloomQuality")]
            pub BloomQuality = crate::BeatSaber::Settings::QualitySettings_BloomQuality;
            #[cfg(feature = "BeatSaber+Settings+QualitySettings+MainEffectOption")]
            pub MainEffectOption = crate::BeatSaber::Settings::QualitySettings_MainEffectOption;
            #[cfg(feature = "BeatSaber+Settings+QualitySettings+MirrorQuality")]
            pub MirrorQuality = crate::BeatSaber::Settings::QualitySettings_MirrorQuality;
            #[cfg(feature = "BeatSaber+Settings+QualitySettings+ObstacleQuality")]
            pub ObstacleQuality = crate::BeatSaber::Settings::QualitySettings_ObstacleQuality;
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+QualitySettings+BloomQuality")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "QualitySettings/BloomQuality")]
    enum QualitySettings_BloomQuality: i32 {
        Game = 0i32,
        LightBaking = 1i32,
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+QualitySettings+MainEffectOption")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "QualitySettings/MainEffectOption")]
    enum QualitySettings_MainEffectOption: i32 {
        Game = 1i32,
        LightBaking = 2i32,
        Off = 0i32,
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+QualitySettings+MirrorQuality")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "QualitySettings/MirrorQuality")]
    enum QualitySettings_MirrorQuality: i32 {
        High = 3i32,
        Low = 1i32,
        Medium = 2i32,
        Off = 0i32,
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+QualitySettings+ObstacleQuality")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "QualitySettings/ObstacleQuality")]
    enum QualitySettings_ObstacleQuality: i32 {
        High = 2i32,
        Low = 0i32,
        Medium = 1i32,
    }
}
