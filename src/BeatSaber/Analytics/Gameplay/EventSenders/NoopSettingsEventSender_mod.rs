use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+NoopSettingsEventSender")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.EventSenders", "NoopSettingsEventSender", feature = "BeatSaber+Analytics+Gameplay+EventSenders+NoopSettingsEventSender")]
    class NoopSettingsEventSender: __il::Il2CppObject {
        implements {
            crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender,
        }
        methods {
            ctor fn New();
            inst fn SendChange(metrics: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, f32>>>);
            inst fn SendColorsOverride(configPayload: __il::Gc<__il::Il2CppString>);
            inst fn SendEnvironmentOverride(configPayload: __il::Gc<__il::Il2CppString>);
            inst fn SendSnapshot(metrics: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, f32>>>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
