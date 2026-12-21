use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Settings+AudioSettingsTracker")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Settings", "AudioSettingsTracker", feature = "BeatSaber+Analytics+Settings+AudioSettingsTracker")]
    class AudioSettingsTracker: __il::Il2CppObject {
        fields {
            pub _sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>,
            pub _hasSnapshot: bool,
            pub _ambientVolumeScale: f32,
            pub _volume: f32,
        }
        methods {
            inst fn DiffAndSend(s: crate::BeatSaber::Settings::AudioSettings);
            ctor fn New(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>);
            inst fn TakeSnapshot(s: crate::BeatSaber::Settings::AudioSettings);
            inst fn _ctor(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>) = ".ctor";
        }
    }
}
