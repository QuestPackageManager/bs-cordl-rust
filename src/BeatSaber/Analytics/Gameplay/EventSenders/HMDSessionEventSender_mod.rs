use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+HMDSessionEventSender")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.EventSenders", "HMDSessionEventSender", feature = "BeatSaber+Analytics+Gameplay+EventSenders+HMDSessionEventSender")]
    class HMDSessionEventSender: crate::BeatSaber::Analytics::Gameplay::EventSenders::EventSenderBase {
        implements {
            crate::BeatSaber::Analytics::Gameplay::EventSenders::IHMDSessionEventSender,
        }
        fields {
            pub _eventsBuilderFactory: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilderFactory>,
            pub _platform: __il::Gc<__il::Il2CppString>,
            pub _startSessionTime: crate::System::DateTime,
            pub _hasOngoingSession: bool,
        }
        methods {
            ctor fn New(analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>, eventsBuilderFactory: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilderFactory>, platform: __il::Gc<__il::Il2CppString>);
            inst fn NewEventsBuilder() -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilder>;
            static fn SegmentNameFor(platform: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn SendHMDSessionEnd();
            inst fn SendHMDSessionStart();
            inst fn _ctor(analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>, eventsBuilderFactory: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilderFactory>, platform: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_CurrentSegment() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
