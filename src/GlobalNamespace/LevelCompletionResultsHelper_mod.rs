use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelCompletionResultsHelper")]
cordl_type! {
    #[il2cpp("", "LevelCompletionResultsHelper", feature = "LevelCompletionResultsHelper")]
    class LevelCompletionResultsHelper: __il::Il2CppObject {
        methods {
            static fn Create(beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>, beatmapObjectExecutionRatings: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapObjectExecutionRating>>>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, gameplayModifiersModel: __il::Gc<crate::GlobalNamespace::GameplayModifiersModelSO>, multipliedScore: i32, modifiedScore: i32, maxCombo: i32, saberActivityValues: __il::Gc<__il::Il2CppArray<f32>>, leftSaberMovementDistance: f32, rightSaberMovementDistance: f32, handActivityValues: __il::Gc<__il::Il2CppArray<f32>>, leftHandMovementDistance: f32, rightHandMovementDistance: f32, levelEndStateType: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType, levelEndAction: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndAction, energy: f32, startSongTime: f32, songTime: f32, invalidated: bool) -> __il::Gc<crate::GlobalNamespace::LevelCompletionResults>;
            static fn ProcessScore(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, playerData: __il::Gc<crate::GlobalNamespace::PlayerData>, playerLevelStats: __il::Gc<crate::GlobalNamespace::PlayerLevelStatsData>, levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>, transformedBeatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>, platformLeaderboardsModel: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel>);
        }
    }
}
