use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelCompletionResultsAnalyticsHelper")]
cordl_type! {
    #[il2cpp("", "LevelCompletionResultsAnalyticsHelper", feature = "LevelCompletionResultsAnalyticsHelper")]
    class LevelCompletionResultsAnalyticsHelper: __il::Il2CppObject {
        methods {
            static fn FillEventData(levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>, eventData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            static fn GetAnalyticsGameplayModifiers(gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>) -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsGameplayModifiers>;
            static fn GetAnalyticsPracticeSettings(practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>) -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapPracticeSettings>;
            static fn GetBeatmapAttemptFinishGameplayEventDataForCampaign(results: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>, levelData: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapLevelData>, isMissionComplete: bool, missionObjectivesResultMask: u8) -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapAttemptEventData>;
            static fn GetBeatmapAttemptFinishGameplayEventDataForMultiplayer(results: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>, levelData: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapLevelData>, matchId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapAttemptEventData>;
            static fn GetStandardBeatmapAttemptFinishGameplayEventData(results: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>, levelData: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapLevelData>) -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapAttemptEventData>;
        }
    }
}
