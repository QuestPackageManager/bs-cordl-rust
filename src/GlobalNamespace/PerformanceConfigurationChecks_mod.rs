use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PerformanceConfigurationChecks")]
cordl_type! {
    #[il2cpp("", "PerformanceConfigurationChecks", feature = "PerformanceConfigurationChecks")]
    class PerformanceConfigurationChecks: __il::Il2CppObject {
        fields {
            pub appConfig: crate::GlobalNamespace::PerformanceConfigurationChecks_AppConfig,
            pub xrConfig: crate::GlobalNamespace::PerformanceConfigurationChecks_XRConfig,
            pub settingsConfig: crate::BeatSaber::Settings::Settings,
            pub playerConfig: crate::GlobalNamespace::PerformanceConfigurationChecks_PlayerConfig,
            pub levelConfig: crate::GlobalNamespace::PerformanceConfigurationChecks_LevelConfig,
            pub invalid: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::PerformanceConfigurationChecks_Mismatch>>,
        }
        types {
            #[cfg(feature = "PerformanceConfigurationChecks+AppConfig")]
            pub AppConfig = crate::GlobalNamespace::PerformanceConfigurationChecks_AppConfig;
            #[cfg(feature = "PerformanceConfigurationChecks+LevelConfig")]
            pub LevelConfig = crate::GlobalNamespace::PerformanceConfigurationChecks_LevelConfig;
            #[cfg(feature = "PerformanceConfigurationChecks+Mismatch")]
            pub Mismatch = crate::GlobalNamespace::PerformanceConfigurationChecks_Mismatch;
            #[cfg(feature = "PerformanceConfigurationChecks+PlayerConfig")]
            pub PlayerConfig = crate::GlobalNamespace::PerformanceConfigurationChecks_PlayerConfig;
            #[cfg(feature = "PerformanceConfigurationChecks+XRConfig")]
            pub XRConfig = crate::GlobalNamespace::PerformanceConfigurationChecks_XRConfig;
        }
        methods {
            inst fn CreateErrorLog() -> __il::Gc<__il::Il2CppString>;
            inst fn IsValid() -> bool;
            ctor fn New();
            inst fn SetExpected(settings: __il::ByRef<crate::BeatSaber::Settings::Settings>, playerSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, modifiers: crate::GlobalNamespace::GameplayModifierMask, recPlayState: __il::Gc<crate::BeatSaber::Automation::RecPlayBehaviourState>) -> bool;
            inst fn VerifyEntry<T>(name: __il::Gc<__il::Il2CppString>, expected: T, actual: T);
            inst fn VerifyExpected(settings: __il::ByRef<crate::BeatSaber::Settings::Settings>, playerSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, modifiers: crate::GlobalNamespace::GameplayModifierMask, recPlayState: __il::Gc<crate::BeatSaber::Automation::RecPlayBehaviourState>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PerformanceConfigurationChecks+AppConfig")]
cordl_type! {
    #[il2cpp("", "PerformanceConfigurationChecks/AppConfig", feature = "PerformanceConfigurationChecks+AppConfig")]
    struct PerformanceConfigurationChecks_AppConfig {
        fields {
            pub targetFrameRate: i32,
            pub systemLanguage: crate::UnityEngine::SystemLanguage,
            pub runInBackground: bool,
            pub backgroundLoadingPriority: crate::UnityEngine::ThreadPriority,
        }
    }
}
#[cfg(feature = "cordl_class_PerformanceConfigurationChecks+LevelConfig")]
cordl_type! {
    #[il2cpp("", "PerformanceConfigurationChecks/LevelConfig", feature = "PerformanceConfigurationChecks+LevelConfig")]
    struct PerformanceConfigurationChecks_LevelConfig {
        fields {
            pub modifiers: crate::GlobalNamespace::GameplayModifierMask,
        }
    }
}
#[cfg(feature = "cordl_class_PerformanceConfigurationChecks+Mismatch")]
cordl_type! {
    #[il2cpp("", "PerformanceConfigurationChecks/Mismatch", feature = "PerformanceConfigurationChecks+Mismatch")]
    struct PerformanceConfigurationChecks_Mismatch {
        fields {
            pub message: __il::Gc<__il::Il2CppString>,
            pub frames: i32,
        }
    }
}
#[cfg(feature = "cordl_class_PerformanceConfigurationChecks+PlayerConfig")]
cordl_type! {
    #[il2cpp("", "PerformanceConfigurationChecks/PlayerConfig", feature = "PerformanceConfigurationChecks+PlayerConfig")]
    struct PerformanceConfigurationChecks_PlayerConfig {
        fields {
            pub leftHanded: bool,
            pub automaticPlayerHeight: bool,
            pub playerHeight: f32,
            pub noteJumpDurationTypeSettings: crate::GlobalNamespace::NoteJumpDurationTypeSettings,
            pub noteJumpFixedDuration: f32,
            pub noteJumpStartBeatOffset: f32,
            pub autoRestart: bool,
            pub headsetHapticIntensity: f32,
            pub arcsHapticFeedback: bool,
            pub reduceDebris: bool,
            pub noFailEffects: bool,
            pub hideNoteSpawnEffect: bool,
            pub arcVisibility: crate::GlobalNamespace::ArcVisibilityType,
            pub saberTrailIntensity: f32,
            pub noTextsAndHuds: bool,
            pub advancedHud: bool,
            pub sfxVolume: f32,
            pub adaptiveSfx: bool,
            pub environmentEffectsFilterDefaultPreset: crate::GlobalNamespace::EnvironmentEffectsFilterPreset,
            pub environmentEffectsFilterExpertPlusPreset: crate::GlobalNamespace::EnvironmentEffectsFilterPreset,
        }
    }
}
#[cfg(feature = "cordl_class_PerformanceConfigurationChecks+XRConfig")]
cordl_type! {
    #[il2cpp("", "PerformanceConfigurationChecks/XRConfig", feature = "PerformanceConfigurationChecks+XRConfig")]
    struct PerformanceConfigurationChecks_XRConfig {
        fields {
            pub enabled: bool,
            pub isDeviceActive: bool,
            pub loadedDeviceName: __il::Gc<__il::Il2CppString>,
            pub stereoRenderingMode: crate::UnityEngine::XR::XRSettings_StereoRenderingMode,
            pub eyeTextureWidth: i32,
            pub eyeTextureHeight: i32,
            pub eyeTextureResolutionScale: f32,
            pub deviceEyeTextureDimension: crate::UnityEngine::Rendering::TextureDimension,
            pub renderViewportScale: f32,
            pub occlusionMaskScale: f32,
            pub useOcclusionMesh: bool,
        }
    }
}
