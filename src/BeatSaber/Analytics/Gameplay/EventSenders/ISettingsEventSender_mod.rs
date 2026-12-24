use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+ISettingsEventSender")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.EventSenders", "ISettingsEventSender", feature = "BeatSaber+Analytics+Gameplay+EventSenders+ISettingsEventSender")]
    interface ISettingsEventSender, contract = ISettingsEventSender_Methods {
        methods {
            virtual(1) fn SendChange(metrics: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, f32>>>);
            virtual(2) fn SendColorsOverride(configPayload: __il::Gc<__il::Il2CppString>);
            virtual(3) fn SendEnvironmentOverride(configPayload: __il::Gc<__il::Il2CppString>);
            virtual(0) fn SendSnapshot(metrics: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, f32>>>) -> bool;
        }
    }
}
