use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LeaderboardScoreUploader")]
cordl_type! {
    #[il2cpp("", "LeaderboardScoreUploader", feature = "LeaderboardScoreUploader")]
    class LeaderboardScoreUploader: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub allScoresDidUploadEvent: __il::Gc<crate::System::Action>,
            pub _scoresToUpload: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LeaderboardScoreUploader_ScoreData>>>,
            pub _scoresToUploadForCurrentPlayer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LeaderboardScoreUploader_ScoreData>>>,
            pub _uploadScoreCallback: __il::Gc<crate::GlobalNamespace::LeaderboardScoreUploader_UploadScoreCallback>,
            pub _playerId: u64,
            pub _uploading: bool,
            pub _fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>,
        }
        consts {
            kScoresToUploadFileName: &'static str = "ScoresToUpload.dat";
        }
        types {
            #[cfg(feature = "LeaderboardScoreUploader+ScoreData")]
            pub ScoreData = crate::GlobalNamespace::LeaderboardScoreUploader_ScoreData;
            #[cfg(feature = "LeaderboardScoreUploader+ScoresToUploadData")]
            pub ScoresToUploadData = crate::GlobalNamespace::LeaderboardScoreUploader_ScoresToUploadData;
            #[cfg(feature = "LeaderboardScoreUploader+UploadScoreCallback")]
            pub UploadScoreCallback = crate::GlobalNamespace::LeaderboardScoreUploader_UploadScoreCallback;
        }
        methods {
            inst fn AddScore(scoreData: __il::Gc<crate::GlobalNamespace::LeaderboardScoreUploader_ScoreData>);
            inst fn Init(uploadScoreCallback: __il::Gc<crate::GlobalNamespace::LeaderboardScoreUploader_UploadScoreCallback>, playerId: u64);
            inst fn LoadScoresToUploadFromFile() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn OnApplicationQuit();
            inst fn SaveScoresToUploadToFile();
            inst fn Uninitialize();
            inst fn UploadScoresCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _UploadScoresCoroutine_b__16_1() -> bool = "<UploadScoresCoroutine>b__16_1";
            inst fn _ctor() = ".ctor";
            inst fn add_allScoresDidUploadEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_allScoresDidUploadEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(feature = "cordl_class_LeaderboardScoreUploader+ScoreData")]
cordl_type! {
    #[il2cpp("", "LeaderboardScoreUploader/ScoreData", feature = "LeaderboardScoreUploader+ScoreData")]
    class LeaderboardScoreUploader_ScoreData: __il::Il2CppObject {
        fields {
            pub _playerId_k__BackingField: u64,
            pub _beatmapKey_k__BackingField: crate::GlobalNamespace::BeatmapKey,
            pub _gameplayModifiers_k__BackingField: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
            pub _multipliedScore_k__BackingField: i32,
            pub _modifiedScore_k__BackingField: i32,
            pub _fullCombo_k__BackingField: bool,
            pub _goodCutsCount_k__BackingField: i32,
            pub _badCutsCount_k__BackingField: i32,
            pub _missedCount_k__BackingField: i32,
            pub _maxCombo_k__BackingField: i32,
            pub uploadAttemptCount: i32,
            pub currentUploadAttemptCount: i32,
        }
        methods {
            ctor fn New(playerId: u64, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, multipliedScore: i32, modifiedScore: i32, fullCombo: bool, goodCutsCount: i32, badCutsCount: i32, missedCount: i32, maxCombo: i32, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn _ctor(playerId: u64, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, multipliedScore: i32, modifiedScore: i32, fullCombo: bool, goodCutsCount: i32, badCutsCount: i32, missedCount: i32, maxCombo: i32, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>) = ".ctor";
            inst fn get_badCutsCount() -> i32;
            inst fn get_beatmapKey() -> crate::GlobalNamespace::BeatmapKey;
            inst fn get_fullCombo() -> bool;
            inst fn get_gameplayModifiers() -> __il::Gc<crate::GlobalNamespace::GameplayModifiers>;
            inst fn get_goodCutsCount() -> i32;
            inst fn get_maxCombo() -> i32;
            inst fn get_missedCount() -> i32;
            inst fn get_modifiedScore() -> i32;
            inst fn get_multipliedScore() -> i32;
            inst fn get_playerId() -> u64;
            inst fn set_badCutsCount(value: i32);
            inst fn set_beatmapKey(value: crate::GlobalNamespace::BeatmapKey);
            inst fn set_fullCombo(value: bool);
            inst fn set_gameplayModifiers(value: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn set_goodCutsCount(value: i32);
            inst fn set_maxCombo(value: i32);
            inst fn set_missedCount(value: i32);
            inst fn set_modifiedScore(value: i32);
            inst fn set_multipliedScore(value: i32);
            inst fn set_playerId(value: u64);
        }
    }
}
#[cfg(feature = "cordl_class_LeaderboardScoreUploader+ScoresToUploadData")]
cordl_type! {
    #[il2cpp("", "LeaderboardScoreUploader/ScoresToUploadData", feature = "LeaderboardScoreUploader+ScoresToUploadData")]
    class LeaderboardScoreUploader_ScoresToUploadData: __il::Il2CppObject {
        fields {
            pub scores: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LeaderboardScoreUploader_ScoreData>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LeaderboardScoreUploader+UploadScoreCallback")]
cordl_type! {
    #[il2cpp("", "LeaderboardScoreUploader/UploadScoreCallback", feature = "LeaderboardScoreUploader+UploadScoreCallback")]
    class LeaderboardScoreUploader_UploadScoreCallback: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(scoreData: __il::Gc<crate::GlobalNamespace::LeaderboardScoreUploader_ScoreData>, completionHandler: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel_UploadScoreCompletionHandler>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<crate::GlobalNamespace::HMAsyncRequest>;
            virtual(13) fn Invoke(scoreData: __il::Gc<crate::GlobalNamespace::LeaderboardScoreUploader_ScoreData>, completionHandler: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel_UploadScoreCompletionHandler>) -> __il::Gc<crate::GlobalNamespace::HMAsyncRequest>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
