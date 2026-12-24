use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlatformLeaderboardsHandler")]
cordl_type! {
    #[il2cpp("", "PlatformLeaderboardsHandler", feature = "PlatformLeaderboardsHandler")]
    class PlatformLeaderboardsHandler: __il::Il2CppObject, contract = PlatformLeaderboardsHandler_Methods {
        methods {
            abstract(4) fn GetScores(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, count: i32, fromRank: i32, scope: crate::GlobalNamespace::PlatformLeaderboardsModel_ScoresScope, referencePlayerId: u64, completionHandler: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel_GetScoresCompletionHandler>) -> __il::Gc<crate::GlobalNamespace::HMAsyncRequest>;
            ctor fn New();
            abstract(5) fn UploadScore(scoreData: __il::Gc<crate::GlobalNamespace::LeaderboardScoreUploader_ScoreData>, completionHandler: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel_UploadScoreCompletionHandler>) -> __il::Gc<crate::GlobalNamespace::HMAsyncRequest>;
            inst fn _ctor() = ".ctor";
        }
    }
}
