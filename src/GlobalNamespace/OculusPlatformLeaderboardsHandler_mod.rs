use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusPlatformLeaderboardsHandler")]
cordl_type! {
    #[il2cpp("", "OculusPlatformLeaderboardsHandler", feature = "OculusPlatformLeaderboardsHandler")]
    class OculusPlatformLeaderboardsHandler: crate::GlobalNamespace::PlatformLeaderboardsHandler {
        fields {
            pub _leaderboardIdsModel: __il::Gc<crate::GlobalNamespace::LeaderboardIdsModel>,
            pub _oculusRequestIds: __il::Gc<crate::System::Collections::Generic::HashSet_1<u64>>,
        }
        consts {
            kAnonymousUserLocalizationKey: &'static str = "ANONYMOUS_USER";
        }
        methods {
            inst fn AddOculusRequest(oculusRequest: __il::Gc<crate::Oculus::Platform::Request>, asyncRequest: __il::Gc<crate::GlobalNamespace::HMAsyncRequest>);
            inst fn CheckMessageForValidRequest(message: __il::Gc<crate::Oculus::Platform::Message>) -> bool;
            virtual(4) fn GetScores(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, count: i32, fromRank: i32, scope: crate::GlobalNamespace::PlatformLeaderboardsModel_ScoresScope, referencePlayerId: u64, completionHandler: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel_GetScoresCompletionHandler>) -> __il::Gc<crate::GlobalNamespace::HMAsyncRequest>;
            ctor fn New();
            virtual(5) fn UploadScore(scoreData: __il::Gc<crate::GlobalNamespace::LeaderboardScoreUploader_ScoreData>, completionHandler: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel_UploadScoreCompletionHandler>) -> __il::Gc<crate::GlobalNamespace::HMAsyncRequest>;
            inst fn _ctor() = ".ctor";
        }
    }
}
