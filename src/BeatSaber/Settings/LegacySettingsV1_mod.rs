use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Settings+LegacySettingsV1")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "LegacySettingsV1", feature = "BeatSaber+Settings+LegacySettingsV1")]
    class LegacySettingsV1: __il::Il2CppObject {
        fields {
            pub roomCenterX: f32,
            pub roomCenterY: f32,
            pub roomCenterZ: f32,
            pub roomRotation: f32,
            pub controllerPositionX: f32,
            pub controllerPositionY: f32,
            pub controllerPositionZ: f32,
            pub controllerRotationX: f32,
            pub controllerRotationY: f32,
            pub controllerRotationZ: f32,
            pub controllersRumbleEnabled: bool,
            pub smoothCameraEnabled: i32,
            pub smoothCameraFieldOfView: f32,
            pub smoothCameraPositionSmooth: f32,
            pub smoothCameraRotationSmooth: f32,
            pub smoothCameraThirdPersonEnabled: i32,
            pub smoothCameraThirdPersonPositionX: f32,
            pub smoothCameraThirdPersonPositionY: f32,
            pub smoothCameraThirdPersonPositionZ: f32,
            pub smoothCameraThirdPersonEulerAnglesX: f32,
            pub smoothCameraThirdPersonEulerAnglesY: f32,
            pub smoothCameraThirdPersonEulerAnglesZ: f32,
            pub volume: f32,
            pub ambientVolumeScale: f32,
            pub overrideAudioLatency: bool,
            pub audioLatency: f32,
            pub language: __il::Gc<__il::Il2CppString>,
            pub pauseButtonPressDurationLevel: i32,
            pub vrResolutionScale: f32,
            pub menuVRResolutionScaleMultiplier: f32,
            pub antiAliasingLevel: i32,
            pub targetFramerate: f32,
            pub mainEffectGraphicsSettings: i32,
            pub bloomGraphicsSettings: i32,
            pub mirrorGraphicsSettings: i32,
            pub screenDisplacementEffectsEnabled: bool,
            pub smokeGraphicsSettings: i32,
            pub burnMarkTrailsEnabled: bool,
            pub maxShockwaveParticles: i32,
            pub maxNumberOfCutSoundEffects: i32,
            pub windowMode: i32,
            pub windowResolutionWidth: i32,
            pub windowResolutionHeight: i32,
            pub useCustomServerEnvironment: bool,
            pub forceGameLiftServerEnvironment: bool,
            pub customServerHostName: __il::Gc<__il::Il2CppString>,
            pub enableMemoryTracker: bool,
            pub enableFPSCounter: bool,
            pub enableFPSRecorder: bool,
        }
        methods {
            inst fn ApplyTo(settings: __il::ByRefMut<crate::BeatSaber::Settings::Settings>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
