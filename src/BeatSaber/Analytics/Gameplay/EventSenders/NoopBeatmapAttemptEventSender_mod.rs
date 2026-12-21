use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+NoopBeatmapAttemptEventSender"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.EventSenders", "NoopBeatmapAttemptEventSender", feature = "BeatSaber+Analytics+Gameplay+EventSenders+NoopBeatmapAttemptEventSender")]
    class NoopBeatmapAttemptEventSender: __il::Il2CppObject {
        implements {
            crate::BeatSaber::Analytics::Gameplay::EventSenders::IBeatmapAttemptEventSender,
        }
        methods {
            ctor fn New();
            inst fn SendAbortedLevel(levelData: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapLevelData>);
            inst fn SendFinishedLevel(eventData: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapAttemptEventData>);
            inst fn SendStartedLevel(levelData: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapLevelData>);
            inst fn _ctor() = ".ctor";
        }
    }
}
