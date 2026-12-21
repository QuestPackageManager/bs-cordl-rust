use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Settings+PlayerSettingsTracker")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Settings", "PlayerSettingsTracker", feature = "BeatSaber+Analytics+Settings+PlayerSettingsTracker")]
    class PlayerSettingsTracker: __il::Il2CppObject {
        fields {
            pub _sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>,
            pub _hasSnapshot: bool,
            pub _adaptiveSfx: bool,
            pub _advancedHud: bool,
            pub _arcVisibility: __il::Gc<__il::Il2CppString>,
            pub _arcsHapticFeedback: bool,
            pub _autoRestart: bool,
            pub _environmentEffectsFilterDefaultPreset: __il::Gc<__il::Il2CppString>,
            pub _environmentEffectsFilterExpertPlusPreset: __il::Gc<__il::Il2CppString>,
            pub _headsetHapticIntensity: f32,
            pub _hideNoteSpawnEffect: bool,
            pub _leftHanded: bool,
            pub _noFailEffects: bool,
            pub _noTextsAndHuds: bool,
            pub _noteJumpDurationTypeSettings: __il::Gc<__il::Il2CppString>,
            pub _noteJumpFixedDuration: f32,
            pub _noteJumpStartBeatOffset: f32,
            pub _playerHeight: f32,
            pub _reduceDebris: bool,
            pub _saberTrailIntensity: f32,
            pub _sfxVolume: f32,
        }
        methods {
            inst fn DiffAndSend(s: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>);
            ctor fn New(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>);
            inst fn TakeSnapshot(s: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>);
            inst fn _ctor(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>) = ".ctor";
        }
    }
}
