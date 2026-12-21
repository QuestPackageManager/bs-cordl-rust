use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Settings+ColorsSettingsTracker")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Settings", "ColorsSettingsTracker", feature = "BeatSaber+Analytics+Settings+ColorsSettingsTracker")]
    class ColorsSettingsTracker: __il::Il2CppObject {
        fields {
            pub _sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>,
            pub _hasSnapshot: bool,
            pub _colorOverrideType: __il::Gc<__il::Il2CppString>,
            pub _overrideDefaultColors: bool,
        }
        methods {
            inst fn DiffAndSend(s: __il::Gc<crate::GlobalNamespace::ColorSchemesSettings>);
            ctor fn New(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>);
            inst fn TakeSnapshot(s: __il::Gc<crate::GlobalNamespace::ColorSchemesSettings>);
            inst fn _ctor(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>) = ".ctor";
        }
    }
}
