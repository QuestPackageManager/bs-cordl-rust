use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Settings+GraphicsSettingsTracker")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Settings", "GraphicsSettingsTracker", feature = "BeatSaber+Analytics+Settings+GraphicsSettingsTracker")]
    class GraphicsSettingsTracker: __il::Il2CppObject {
        fields {
            pub _sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>,
            pub _hasSnapshot: bool,
            pub _antiAliasingLevel: i32,
            pub _bloom: __il::Gc<__il::Il2CppString>,
            pub _burnMarkTrails: bool,
            pub _mainEffect: __il::Gc<__il::Il2CppString>,
            pub _maxNumberOfCutSoundEffects: i32,
            pub _maxQueuedFrames: i32,
            pub _maxShockwaveParticles: i32,
            pub _menuVRResolutionScaleMultiplier: f32,
            pub _mirror: __il::Gc<__il::Il2CppString>,
            pub _obstacles: __il::Gc<__il::Il2CppString>,
            pub _renderViewportScale: f32,
            pub _screenDisplacementEffects: bool,
            pub _smokeGraphics: bool,
            pub _targetFramerate: i32,
            pub _vSyncCount: i32,
            pub _vrResolutionScale: f32,
        }
        methods {
            inst fn DiffAndSend(s: crate::BeatSaber::Settings::QualitySettings);
            ctor fn New(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>);
            inst fn TakeSnapshot(s: crate::BeatSaber::Settings::QualitySettings);
            inst fn _ctor(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>) = ".ctor";
        }
    }
}
