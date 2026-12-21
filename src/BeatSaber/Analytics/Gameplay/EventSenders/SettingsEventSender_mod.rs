use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+SettingsEventSender")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.EventSenders", "SettingsEventSender", feature = "BeatSaber+Analytics+Gameplay+EventSenders+SettingsEventSender")]
    class SettingsEventSender: crate::BeatSaber::Analytics::Gameplay::EventSenders::EventSenderBase {
        implements {
            crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender,
        }
        fields {
            pub _eventsBuilderFactory: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilderFactory>,
        }
        methods {
            ctor fn New(analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>, eventsBuilderFactory: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilderFactory>);
            inst fn SendChange(metrics: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, f32>>>);
            inst fn SendColorsOverride(configPayload: __il::Gc<__il::Il2CppString>);
            inst fn SendCustomEvent(payload: __il::Gc<__il::Il2CppString>, eventType: __il::Gc<crate::BeatSaber::Analytics::Gameplay::Events::SpaceshipEventType>);
            inst fn SendEnvironmentOverride(configPayload: __il::Gc<__il::Il2CppString>);
            inst fn SendMetrics(metrics: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, f32>>>) -> bool;
            inst fn SendSnapshot(metrics: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, f32>>>) -> bool;
            inst fn _ctor(analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>, eventsBuilderFactory: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilderFactory>) = ".ctor";
            inst fn get_SegmentName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
