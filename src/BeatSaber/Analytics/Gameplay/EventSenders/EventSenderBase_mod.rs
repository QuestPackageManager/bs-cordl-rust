use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+EventSenderBase")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.EventSenders", "EventSenderBase", feature = "BeatSaber+Analytics+Gameplay+EventSenders+EventSenderBase")]
    class EventSenderBase: __il::Il2CppObject {
        fields {
            pub _analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>,
        }
        methods {
            static fn GetSegmentName(levelData: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapLevelData>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>);
            inst fn SendEventsBatch(eventsBuilder: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilder>);
            inst fn _ctor(analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>) = ".ctor";
        }
    }
}
