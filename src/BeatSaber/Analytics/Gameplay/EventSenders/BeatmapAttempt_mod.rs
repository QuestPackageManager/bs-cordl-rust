use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+BeatmapAttempt")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.EventSenders", "BeatmapAttempt", feature = "BeatSaber+Analytics+Gameplay+EventSenders+BeatmapAttempt")]
    class BeatmapAttempt: crate::BeatSaber::Analytics::Gameplay::EventSenders::EventSenderBase {
        implements {
            crate::BeatSaber::Analytics::Gameplay::EventSenders::IBeatmapAttemptEventSender,
        }
        fields {
            pub _eventsBuilderFactory: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilderFactory>,
        }
        methods {
            inst fn GetBuilderForBeatmapAttempt(eventData: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapAttemptEventData>) -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilder>;
            ctor fn New(analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>, eventsBuilderFactory: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilderFactory>);
            inst fn NewEventsBuilder() -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilder>;
            inst fn SendAbortedLevel(levelData: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapLevelData>);
            inst fn SendFinishedLevel(eventData: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapAttemptEventData>);
            inst fn SendStartedLevel(levelData: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapLevelData>);
            inst fn _ctor(analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>, eventsBuilderFactory: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilderFactory>) = ".ctor";
        }
    }
}
