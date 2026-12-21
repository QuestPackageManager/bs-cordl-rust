use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Settings+ControllerSettingsTracker")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Settings", "ControllerSettingsTracker", feature = "BeatSaber+Analytics+Settings+ControllerSettingsTracker")]
    class ControllerSettingsTracker: __il::Il2CppObject {
        fields {
            pub _sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>,
            pub _hasSnapshot: bool,
            pub _hapticFeedback: bool,
        }
        methods {
            inst fn DiffAndSend(s: crate::BeatSaber::Settings::ControllerSettings);
            ctor fn New(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>);
            inst fn TakeSnapshot(s: crate::BeatSaber::Settings::ControllerSettings);
            inst fn _ctor(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>) = ".ctor";
        }
    }
}
