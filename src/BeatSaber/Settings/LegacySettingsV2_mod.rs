use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Settings+LegacySettingsV2")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "LegacySettingsV2", feature = "BeatSaber+Settings+LegacySettingsV2")]
    class LegacySettingsV2: __il::Il2CppObject {
        fields {
            pub mainSettings: __il::Gc<crate::BeatSaber::Settings::LegacySettingsV2_MainSettings>,
            pub graphicSettings: __il::Gc<crate::BeatSaber::Settings::LegacySettingsV2_GraphicSettings>,
        }
        types {
            #[cfg(feature = "BeatSaber+Settings+LegacySettingsV2+AudioSettings")]
            pub AudioSettings = crate::BeatSaber::Settings::LegacySettingsV2_AudioSettings;
            #[cfg(feature = "BeatSaber+Settings+LegacySettingsV2+BloomPrepassTextureEffectPreset")]
            pub BloomPrepassTextureEffectPreset = crate::BeatSaber::Settings::LegacySettingsV2_BloomPrepassTextureEffectPreset;
            #[cfg(feature = "BeatSaber+Settings+LegacySettingsV2+ControllerSettings")]
            pub ControllerSettings = crate::BeatSaber::Settings::LegacySettingsV2_ControllerSettings;
            #[cfg(feature = "BeatSaber+Settings+LegacySettingsV2+CustomServerSettings")]
            pub CustomServerSettings = crate::BeatSaber::Settings::LegacySettingsV2_CustomServerSettings;
            #[cfg(feature = "BeatSaber+Settings+LegacySettingsV2+DebugSettings")]
            pub DebugSettings = crate::BeatSaber::Settings::LegacySettingsV2_DebugSettings;
            #[cfg(feature = "BeatSaber+Settings+LegacySettingsV2+FoveatedRenderingLevel")]
            pub FoveatedRenderingLevel = crate::BeatSaber::Settings::LegacySettingsV2_FoveatedRenderingLevel;
            #[cfg(feature = "BeatSaber+Settings+LegacySettingsV2+GraphicSettings")]
            pub GraphicSettings = crate::BeatSaber::Settings::LegacySettingsV2_GraphicSettings;
            #[cfg(feature = "BeatSaber+Settings+LegacySettingsV2+MainEffectPreset")]
            pub MainEffectPreset = crate::BeatSaber::Settings::LegacySettingsV2_MainEffectPreset;
            #[cfg(feature = "BeatSaber+Settings+LegacySettingsV2+MainSettings")]
            pub MainSettings = crate::BeatSaber::Settings::LegacySettingsV2_MainSettings;
            #[cfg(feature = "BeatSaber+Settings+LegacySettingsV2+MirrorQualityPreset")]
            pub MirrorQualityPreset = crate::BeatSaber::Settings::LegacySettingsV2_MirrorQualityPreset;
            #[cfg(feature = "BeatSaber+Settings+LegacySettingsV2+ObstaclesQuality")]
            pub ObstaclesQuality = crate::BeatSaber::Settings::LegacySettingsV2_ObstaclesQuality;
            #[cfg(feature = "BeatSaber+Settings+LegacySettingsV2+PerformancePreset")]
            pub PerformancePreset = crate::BeatSaber::Settings::LegacySettingsV2_PerformancePreset;
            #[cfg(feature = "BeatSaber+Settings+LegacySettingsV2+ProcessorPerformanceLevel")]
            pub ProcessorPerformanceLevel = crate::BeatSaber::Settings::LegacySettingsV2_ProcessorPerformanceLevel;
            #[cfg(feature = "BeatSaber+Settings+LegacySettingsV2+SmoothCameraSettings")]
            pub SmoothCameraSettings = crate::BeatSaber::Settings::LegacySettingsV2_SmoothCameraSettings;
            #[cfg(feature = "BeatSaber+Settings+LegacySettingsV2+WindowMode")]
            pub WindowMode = crate::BeatSaber::Settings::LegacySettingsV2_WindowMode;
        }
        methods {
            inst fn ApplyTo(settings: __il::ByRefMut<crate::BeatSaber::Settings::Settings>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+LegacySettingsV2+AudioSettings")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "LegacySettingsV2/AudioSettings", feature = "BeatSaber+Settings+LegacySettingsV2+AudioSettings")]
    class LegacySettingsV2_AudioSettings: __il::Il2CppObject {
        fields {
            pub volume: f32,
            pub ambientVolumeScale: f32,
            pub overrideAudioLatency: bool,
            pub audioLatency: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+LegacySettingsV2+BloomPrepassTextureEffectPreset")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "LegacySettingsV2/BloomPrepassTextureEffectPreset")]
    enum LegacySettingsV2_BloomPrepassTextureEffectPreset: i32 {
        HD = 0i32,
        HDWithoutToneMapping = 1i32,
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+LegacySettingsV2+ControllerSettings")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "LegacySettingsV2/ControllerSettings", feature = "BeatSaber+Settings+LegacySettingsV2+ControllerSettings")]
    class LegacySettingsV2_ControllerSettings: __il::Il2CppObject {
        fields {
            pub positionOffset: crate::Unity::Mathematics::float3,
            pub rotationOffset: crate::Unity::Mathematics::float3,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+LegacySettingsV2+CustomServerSettings")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "LegacySettingsV2/CustomServerSettings", feature = "BeatSaber+Settings+LegacySettingsV2+CustomServerSettings")]
    class LegacySettingsV2_CustomServerSettings: __il::Il2CppObject {
        fields {
            pub useCustomServerEnvironment: bool,
            pub forceGameLiftServerEnvironment: bool,
            pub customServerHostName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+LegacySettingsV2+DebugSettings")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "LegacySettingsV2/DebugSettings", feature = "BeatSaber+Settings+LegacySettingsV2+DebugSettings")]
    class LegacySettingsV2_DebugSettings: __il::Il2CppObject {
        fields {
            pub enableFpsCounter: bool,
            pub enableFpsRecorder: bool,
            pub enableMemoryTracker: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+LegacySettingsV2+FoveatedRenderingLevel")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "LegacySettingsV2/FoveatedRenderingLevel")]
    enum LegacySettingsV2_FoveatedRenderingLevel: i32 {
        High = 3i32,
        HighTop = 4i32,
        Low = 1i32,
        Medium = 2i32,
        Off = 0i32,
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+LegacySettingsV2+GraphicSettings")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "LegacySettingsV2/GraphicSettings", feature = "BeatSaber+Settings+LegacySettingsV2+GraphicSettings")]
    class LegacySettingsV2_GraphicSettings: __il::Il2CppObject {
        fields {
            pub performancePresetKey: __il::Gc<__il::Il2CppString>,
            pub customPreset: __il::Gc<crate::BeatSaber::Settings::LegacySettingsV2_PerformancePreset>,
            pub windowMode: crate::BeatSaber::Settings::LegacySettingsV2_WindowMode,
            pub windowResolution: crate::Unity::Mathematics::int2,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+LegacySettingsV2+MainEffectPreset")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "LegacySettingsV2/MainEffectPreset")]
    enum LegacySettingsV2_MainEffectPreset: i32 {
        Off = 0i32,
        Pyramid = 1i32,
        PyramidForBaking = 2i32,
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+LegacySettingsV2+MainSettings")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "LegacySettingsV2/MainSettings", feature = "BeatSaber+Settings+LegacySettingsV2+MainSettings")]
    class LegacySettingsV2_MainSettings: __il::Il2CppObject {
        fields {
            pub audioSettings: __il::Gc<crate::BeatSaber::Settings::LegacySettingsV2_AudioSettings>,
            pub smoothCameraSettings: __il::Gc<crate::BeatSaber::Settings::LegacySettingsV2_SmoothCameraSettings>,
            pub controllerSettings: __il::Gc<crate::BeatSaber::Settings::LegacySettingsV2_ControllerSettings>,
            pub customServerSettings: __il::Gc<crate::BeatSaber::Settings::LegacySettingsV2_CustomServerSettings>,
            pub debugSettings: __il::Gc<crate::BeatSaber::Settings::LegacySettingsV2_DebugSettings>,
            pub language: __il::Gc<__il::Il2CppString>,
            pub pauseButtonPressDurationLevel: i32,
            pub roomCenter: crate::Unity::Mathematics::float3,
            pub roomRotation: f32,
            pub hapticFeedback: bool,
            pub createScreenshotDuringTheGame: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+LegacySettingsV2+MirrorQualityPreset")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "LegacySettingsV2/MirrorQualityPreset")]
    enum LegacySettingsV2_MirrorQualityPreset: i32 {
        Fake = 1i32,
        Off = 0i32,
        RenderedHQ = 3i32,
        RenderedLQ = 2i32,
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+LegacySettingsV2+ObstaclesQuality")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "LegacySettingsV2/ObstaclesQuality")]
    enum LegacySettingsV2_ObstaclesQuality: i32 {
        DefaultObstacleQualityBaseOnDisplacement = 0i32,
        ObstacleHW = 3i32,
        ObstacleLW = 2i32,
        TexturedObstacle = 1i32,
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+LegacySettingsV2+PerformancePreset")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "LegacySettingsV2/PerformancePreset", feature = "BeatSaber+Settings+LegacySettingsV2+PerformancePreset")]
    class LegacySettingsV2_PerformancePreset: __il::Il2CppObject {
        fields {
            pub presetNameLocalizationTag: __il::Gc<__il::Il2CppString>,
            pub renderViewportScale: f32,
            pub vrResolutionScale: f32,
            pub menuVRResolutionScaleMultiplier: f32,
            pub antiAliasingLevel: i32,
            pub targetFramerate: f32,
            pub vSyncCount: i32,
            pub maxQueuedFrames: i32,
            pub smokeGraphics: bool,
            pub depthTexture: bool,
            pub burnMarkTrails: bool,
            pub screenDisplacementEffects: bool,
            pub maxShockwaveParticles: i32,
            pub maxNumberOfCutSoundEffects: i32,
            pub mirrorGraphics: crate::BeatSaber::Settings::LegacySettingsV2_MirrorQualityPreset,
            pub mainEffectGraphics: crate::BeatSaber::Settings::LegacySettingsV2_MainEffectPreset,
            pub bloomPrePassTextureEffect: crate::BeatSaber::Settings::LegacySettingsV2_BloomPrepassTextureEffectPreset,
            pub obstaclesQuality: crate::BeatSaber::Settings::LegacySettingsV2_ObstaclesQuality,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+LegacySettingsV2+ProcessorPerformanceLevel")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "LegacySettingsV2/ProcessorPerformanceLevel")]
    enum LegacySettingsV2_ProcessorPerformanceLevel: i32 {
        Boost = 3i32,
        PowerSavings = 0i32,
        SustainedHigh = 2i32,
        SustainedLow = 1i32,
        Unknown = -1i32,
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+LegacySettingsV2+SmoothCameraSettings")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "LegacySettingsV2/SmoothCameraSettings", feature = "BeatSaber+Settings+LegacySettingsV2+SmoothCameraSettings")]
    class LegacySettingsV2_SmoothCameraSettings: __il::Il2CppObject {
        fields {
            pub enabled: bool,
            pub fov: f32,
            pub rotationSmooth: f32,
            pub positionSmooth: f32,
            pub thirdPersonEnabled: bool,
            pub thirdPersonPosition: crate::Unity::Mathematics::float3,
            pub thirdPersonEulerAngles: crate::Unity::Mathematics::float3,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+LegacySettingsV2+WindowMode")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "LegacySettingsV2/WindowMode")]
    enum LegacySettingsV2_WindowMode: i32 {
        Fullscreen = 1i32,
        Windowed = 0i32,
    }
}
