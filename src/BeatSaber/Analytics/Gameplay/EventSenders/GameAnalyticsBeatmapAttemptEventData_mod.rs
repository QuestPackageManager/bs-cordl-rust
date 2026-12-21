use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+GameAnalyticsBeatmapAttemptEventData"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.EventSenders", "GameAnalyticsBeatmapAttemptEventData", feature = "BeatSaber+Analytics+Gameplay+EventSenders+GameAnalyticsBeatmapAttemptEventData")]
    class GameAnalyticsBeatmapAttemptEventData: __il::Il2CppObject {
        fields {
            pub duration: u32,
            pub isClear: bool,
            pub score: i64,
            pub modifiedScore: i64,
            pub maxCombo: i32,
            pub rank: i32,
            pub isFullCombo: bool,
            pub goodCuts: i32,
            pub badCuts: i32,
            pub misses: i32,
            pub bombsHit: i32,
            pub isEndStateRestart: bool,
            pub isEndStateQuit: bool,
            pub isMissionComplete: bool,
            pub missionCompletionMask: u32,
            pub matchID: __il::Gc<__il::Il2CppString>,
            pub levelData: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapLevelData>,
        }
        methods {
            ctor fn New(levelData: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapLevelData>, isEndStateQuit: bool, isEndStateRestart: bool, isClear: bool, rank: i32, modifiedScore: i32, score: i32, isFullCombo: bool, maxCombo: i32, duration: u32, goodCuts: i32, badCuts: i32, misses: i32, bombsHit: i32);
            inst fn _ctor(levelData: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapLevelData>, isEndStateQuit: bool, isEndStateRestart: bool, isClear: bool, rank: i32, modifiedScore: i32, score: i32, isFullCombo: bool, maxCombo: i32, duration: u32, goodCuts: i32, badCuts: i32, misses: i32, bombsHit: i32) = ".ctor";
        }
    }
}
