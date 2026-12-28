use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlatformLeaderboardsModel")]
cordl_type! {
    #[il2cpp("", "PlatformLeaderboardsModel", feature = "PlatformLeaderboardsModel")]
    class PlatformLeaderboardsModel: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _gameplayModifiersModel: __il::Gc<crate::GlobalNamespace::GameplayModifiersModelSO>,
            pub _leaderboardScoreUploader: __il::Gc<crate::GlobalNamespace::LeaderboardScoreUploader>,
            pub _platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>,
            pub _platformLeaderboardsHandler: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsHandler>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub allScoresDidUploadEvent: __il::Gc<crate::System::Action>,
            pub _currentGetScoreRequest: __il::Gc<crate::GlobalNamespace::HMAsyncRequest>,
            pub _state: crate::GlobalNamespace::PlatformLeaderboardsModel_State,
            pub _playerId: u64,
        }
        types {
            #[cfg(feature = "PlatformLeaderboardsModel+GetScoresCompletionHandler")]
            pub GetScoresCompletionHandler = crate::GlobalNamespace::PlatformLeaderboardsModel_GetScoresCompletionHandler;
            #[cfg(feature = "PlatformLeaderboardsModel+GetScoresResult")]
            pub GetScoresResult = crate::GlobalNamespace::PlatformLeaderboardsModel_GetScoresResult;
            #[cfg(feature = "PlatformLeaderboardsModel+LeaderboardScore")]
            pub LeaderboardScore = crate::GlobalNamespace::PlatformLeaderboardsModel_LeaderboardScore;
            #[cfg(feature = "PlatformLeaderboardsModel+ScoresScope")]
            pub ScoresScope = crate::GlobalNamespace::PlatformLeaderboardsModel_ScoresScope;
            #[cfg(feature = "PlatformLeaderboardsModel+State")]
            pub State = crate::GlobalNamespace::PlatformLeaderboardsModel_State;
            #[cfg(feature = "PlatformLeaderboardsModel+UploadScoreCompletionHandler")]
            pub UploadScoreCompletionHandler = crate::GlobalNamespace::PlatformLeaderboardsModel_UploadScoreCompletionHandler;
            #[cfg(feature = "PlatformLeaderboardsModel+UploadScoreResult")]
            pub UploadScoreResult = crate::GlobalNamespace::PlatformLeaderboardsModel_UploadScoreResult;
        }
        methods {
            inst fn GetFriendsScores(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, count: i32, fromRank: i32, completionHandler: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel_GetScoresCompletionHandler>) -> __il::Gc<crate::GlobalNamespace::HMAsyncRequest>;
            inst fn GetScoresAroundPlayer(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, count: i32, completionHandler: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel_GetScoresCompletionHandler>) -> __il::Gc<crate::GlobalNamespace::HMAsyncRequest>;
            inst fn GetScores_BeatmapKey_PlatformLeaderboardsModel_ScoresScope_PlatformLeaderboardsModel_GetScoresCompletionHandler0(beatmapKey: crate::GlobalNamespace::BeatmapKey, count: i32, fromRank: i32, scope: crate::GlobalNamespace::PlatformLeaderboardsModel_ScoresScope, completionHandler: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel_GetScoresCompletionHandler>) -> __il::Gc<crate::GlobalNamespace::HMAsyncRequest> = "GetScores";
            inst fn GetScores_ByRef_PlatformLeaderboardsModel_GetScoresCompletionHandler1(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, count: i32, fromRank: i32, completionHandler: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel_GetScoresCompletionHandler>) -> __il::Gc<crate::GlobalNamespace::HMAsyncRequest> = "GetScores";
            inst fn HandleAllScoresDidUpload();
            inst fn Initialize();
            inst fn InitializeForUserInfo(userId: u64);
            ctor fn New();
            inst fn OnDestroy();
            inst fn UploadScore_ByRef_i32_i32_i32__cordl_bool_i32_i32_i32_i32_f32_GameplayModifiers1(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, multipliedScore: i32, modifiedScore: i32, maxPossibleMultipliedScore: i32, fullCombo: bool, goodCutsCount: i32, badCutsCount: i32, missedCount: i32, maxCombo: i32, energy: f32, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>) = "UploadScore";
            inst fn UploadScore_LeaderboardScoreUploader_ScoreData_PlatformLeaderboardsModel_UploadScoreCompletionHandler0(scoreData: __il::Gc<crate::GlobalNamespace::LeaderboardScoreUploader_ScoreData>, completionHandler: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel_UploadScoreCompletionHandler>) -> __il::Gc<crate::GlobalNamespace::HMAsyncRequest> = "UploadScore";
            inst fn _ctor() = ".ctor";
            inst fn add_allScoresDidUploadEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_initialized() -> bool;
            inst fn get_playerId() -> u64;
            inst fn remove_allScoresDidUploadEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(feature = "cordl_class_PlatformLeaderboardsModel+GetScoresCompletionHandler")]
cordl_type! {
    #[il2cpp("", "PlatformLeaderboardsModel/GetScoresCompletionHandler", feature = "PlatformLeaderboardsModel+GetScoresCompletionHandler")]
    class PlatformLeaderboardsModel_GetScoresCompletionHandler: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(result: crate::GlobalNamespace::PlatformLeaderboardsModel_GetScoresResult, scores: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel_LeaderboardScore>>>, referencePlayerScoreIndex: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(result: crate::GlobalNamespace::PlatformLeaderboardsModel_GetScoresResult, scores: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel_LeaderboardScore>>>, referencePlayerScoreIndex: i32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlatformLeaderboardsModel+GetScoresResult")]
cordl_type! {
    #[il2cpp("", "PlatformLeaderboardsModel/GetScoresResult")]
    enum PlatformLeaderboardsModel_GetScoresResult: i32 {
        _cordl_Ok = 0i32 => "Ok",
        Failed = 1i32,
        FailedTooManyRequests = 2i32,
    }
}
#[cfg(feature = "cordl_class_PlatformLeaderboardsModel+LeaderboardScore")]
cordl_type! {
    #[il2cpp("", "PlatformLeaderboardsModel/LeaderboardScore", feature = "PlatformLeaderboardsModel+LeaderboardScore")]
    class PlatformLeaderboardsModel_LeaderboardScore: __il::Il2CppObject {
        implements {
            crate::System::IComparable_1<__il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel_LeaderboardScore>>,
        }
        fields {
            pub score: i32,
            pub rank: i32,
            pub playerName: __il::Gc<__il::Il2CppString>,
            pub playerId: u64,
        }
        methods {
            inst fn CompareTo(other: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel_LeaderboardScore>) -> i32;
            ctor fn New(score: i32, rank: i32, playerName: __il::Gc<__il::Il2CppString>, playerId: u64);
            inst fn _ctor(score: i32, rank: i32, playerName: __il::Gc<__il::Il2CppString>, playerId: u64) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlatformLeaderboardsModel+ScoresScope")]
cordl_type! {
    #[il2cpp("", "PlatformLeaderboardsModel/ScoresScope")]
    enum PlatformLeaderboardsModel_ScoresScope: i32 {
        Global = 0i32,
        AroundPlayer = 1i32,
        Friends = 2i32,
    }
}
#[cfg(feature = "cordl_class_PlatformLeaderboardsModel+State")]
cordl_type! {
    #[il2cpp("", "PlatformLeaderboardsModel/State")]
    enum PlatformLeaderboardsModel_State: i32 {
        NotInitialized = 0i32,
        Initializing = 1i32,
        Initialized = 2i32,
    }
}
#[cfg(feature = "cordl_class_PlatformLeaderboardsModel+UploadScoreCompletionHandler")]
cordl_type! {
    #[il2cpp("", "PlatformLeaderboardsModel/UploadScoreCompletionHandler", feature = "PlatformLeaderboardsModel+UploadScoreCompletionHandler")]
    class PlatformLeaderboardsModel_UploadScoreCompletionHandler: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(result: crate::GlobalNamespace::PlatformLeaderboardsModel_UploadScoreResult, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(result: crate::GlobalNamespace::PlatformLeaderboardsModel_UploadScoreResult);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlatformLeaderboardsModel+UploadScoreResult")]
cordl_type! {
    #[il2cpp("", "PlatformLeaderboardsModel/UploadScoreResult")]
    enum PlatformLeaderboardsModel_UploadScoreResult: i32 {
        _cordl_Ok = 0i32 => "Ok",
        Failed = 1i32,
        FailedTooManyRequests = 2i32,
    }
}
