use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TestPlatformLeaderboardsHandler")]
cordl_type! {
    #[il2cpp("", "TestPlatformLeaderboardsHandler", feature = "TestPlatformLeaderboardsHandler")]
    class TestPlatformLeaderboardsHandler: crate::GlobalNamespace::PlatformLeaderboardsHandler {
        methods {
            virtual(4) fn GetScores(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, count: i32, fromRank: i32, scope: crate::GlobalNamespace::PlatformLeaderboardsModel_ScoresScope, referencePlayerId: u64, completionHandler: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel_GetScoresCompletionHandler>) -> __il::Gc<crate::GlobalNamespace::HMAsyncRequest>;
            ctor fn New();
            virtual(5) fn UploadScore(scoreData: __il::Gc<crate::GlobalNamespace::LeaderboardScoreUploader_ScoreData>, completionHandler: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel_UploadScoreCompletionHandler>) -> __il::Gc<crate::GlobalNamespace::HMAsyncRequest>;
            inst fn _ctor() = ".ctor";
        }
    }
}
