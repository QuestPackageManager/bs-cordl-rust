use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Settings+MiscSettingsTracker")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Settings", "MiscSettingsTracker", feature = "BeatSaber+Analytics+Settings+MiscSettingsTracker")]
    class MiscSettingsTracker: __il::Il2CppObject {
        fields {
            pub _sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>,
            pub _hasSnapshot: bool,
            pub _pauseButtonResponse: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn DiffAndSend(s: crate::BeatSaber::Settings::MiscSettings);
            ctor fn New(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>);
            inst fn TakeSnapshot(s: crate::BeatSaber::Settings::MiscSettings);
            inst fn _ctor(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>) = ".ctor";
        }
    }
}
