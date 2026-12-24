use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+IBeatmapAttemptEventSender")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.EventSenders", "IBeatmapAttemptEventSender", feature = "BeatSaber+Analytics+Gameplay+EventSenders+IBeatmapAttemptEventSender")]
    interface IBeatmapAttemptEventSender, contract = IBeatmapAttemptEventSender_Methods {
        methods {
            virtual(2) fn SendAbortedLevel(levelData: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapLevelData>);
            virtual(1) fn SendFinishedLevel(eventData: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapAttemptEventData>);
            virtual(0) fn SendStartedLevel(levelData: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapLevelData>);
        }
    }
}
