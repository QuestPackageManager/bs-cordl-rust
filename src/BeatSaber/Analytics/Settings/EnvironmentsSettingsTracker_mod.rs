use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Settings+EnvironmentsSettingsTracker")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Settings", "EnvironmentsSettingsTracker", feature = "BeatSaber+Analytics+Settings+EnvironmentsSettingsTracker")]
    class EnvironmentsSettingsTracker: __il::Il2CppObject {
        fields {
            pub _sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>,
            pub _hasSnapshot: bool,
            pub _overrideEnvironments: bool,
        }
        methods {
            inst fn DiffAndSend(s: __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>);
            ctor fn New(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>);
            inst fn TakeSnapshot(s: __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>);
            inst fn _ctor(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>) = ".ctor";
        }
    }
}
