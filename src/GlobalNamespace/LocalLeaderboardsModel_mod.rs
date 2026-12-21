use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LocalLeaderboardsModel")]
cordl_type! {
    #[il2cpp("", "LocalLeaderboardsModel", feature = "LocalLeaderboardsModel")]
    class LocalLeaderboardsModel: __il::Il2CppObject {
        fields {
            pub newScoreWasAddedToLeaderboardEvent: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardType>>,
            pub _fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>,
            pub _maxNumberOfScoresInLeaderboard: i32,
            pub _lastScorePositions: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardType, i32>>,
            pub _lastScoreLeaderboardId: __il::Gc<__il::Il2CppString>,
            pub _leaderboardsData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardData>>>,
            pub _dailyLeaderboardsData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardData>>>,
        }
        consts {
            kLocalDailyLeaderboardsFileName: &'static str = "LocalDailyLeaderboards.dat";
            kLocalLeaderboardsFileName: &'static str = "LocalLeaderboards.dat";
        }
        types {
            #[cfg(feature = "LocalLeaderboardsModel+LeaderboardData")]
            pub LeaderboardData = crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardData;
            #[cfg(feature = "LocalLeaderboardsModel+LeaderboardType")]
            pub LeaderboardType = crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardType;
            #[cfg(feature = "LocalLeaderboardsModel+SavedLeaderboardsData")]
            pub SavedLeaderboardsData = crate::GlobalNamespace::LocalLeaderboardsModel_SavedLeaderboardsData;
            #[cfg(feature = "LocalLeaderboardsModel+ScoreData")]
            pub ScoreData = crate::GlobalNamespace::LocalLeaderboardsModel_ScoreData;
        }
        methods {
            inst fn AddScore_Il2CppString_i32__cordl_bool1(leaderboardId: __il::Gc<__il::Il2CppString>, playerName: __il::Gc<__il::Il2CppString>, score: i32, fullCombo: bool) = "AddScore";
            inst fn AddScore_LocalLeaderboardsModel_LeaderboardType_Il2CppString_i32__cordl_bool0(leaderboardId: __il::Gc<__il::Il2CppString>, leaderboardType: crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardType, playerName: __il::Gc<__il::Il2CppString>, score: i32, fullCombo: bool) = "AddScore";
            static fn AppendLeaderboardScores(main: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LocalLeaderboardsModel_ScoreData>>>, tail: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LocalLeaderboardsModel_ScoreData>>>, maxNumberOfScores: i32);
            inst fn ClearAllLeaderboardsAsync(deleteLeaderboardFile: bool) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ClearLastScorePosition();
            inst fn ClearLeaderboard(leaderboardId: __il::Gc<__il::Il2CppString>);
            inst fn GetCurrentTimestamp() -> i64;
            inst fn GetHighScore(leaderboardId: __il::Gc<__il::Il2CppString>, leaderboardType: crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardType) -> i32;
            inst fn GetLastScorePosition(leaderboardId: __il::Gc<__il::Il2CppString>, leaderboardType: crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardType) -> i32;
            inst fn GetLeaderboardData(leaderboardId: __il::Gc<__il::Il2CppString>, leaderboardType: crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardType) -> __il::Gc<crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardData>;
            inst fn GetLeaderboardsData(leaderboardType: crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardType) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardData>>>;
            inst fn GetPositionInLeaderboard(leaderboardId: __il::Gc<__il::Il2CppString>, leaderboardType: crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardType, score: i32) -> i32;
            inst fn GetScores(leaderboardId: __il::Gc<__il::Il2CppString>, leaderboardType: crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardType) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LocalLeaderboardsModel_ScoreData>>>;
            inst fn Load();
            inst fn LoadAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn LoadInternal();
            inst fn LoadLeaderboardsData(filename: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardData>>>;
            inst fn LoadLeaderboardsDataAsync(filename: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardData>>>>>;
            static fn LoadLeaderboardsDataInternal(savedLeaderboardsData: __il::Gc<crate::GlobalNamespace::LocalLeaderboardsModel_SavedLeaderboardsData>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardData>>>;
            static fn MigrateQuestLeaderboards(leaderboardDataList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardData>>>, maxNumberOfScores: i32);
            ctor fn New(fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>, localLeaderboardsSettingsSo: __il::Gc<crate::GlobalNamespace::LocalLeaderboardsSettingsSO>);
            inst fn SaveAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn SaveLeaderboardsData(filename: __il::Gc<__il::Il2CppString>, leaderboardsData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardData>>>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn SaveLeaderboardsDataAsync(filename: __il::Gc<__il::Il2CppString>, json: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn UpdateDailyLeaderboard(leaderboardId: __il::Gc<__il::Il2CppString>);
            inst fn WillScoreGoIntoLeaderboard_LocalLeaderboardsModel_LeaderboardType_i32_0(leaderboardId: __il::Gc<__il::Il2CppString>, leaderboardType: crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardType, score: i32) -> bool = "WillScoreGoIntoLeaderboard";
            inst fn WillScoreGoIntoLeaderboard_i32_1(leaderboardId: __il::Gc<__il::Il2CppString>, score: i32) -> bool = "WillScoreGoIntoLeaderboard";
            inst fn _ctor(fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>, localLeaderboardsSettingsSo: __il::Gc<crate::GlobalNamespace::LocalLeaderboardsSettingsSO>) = ".ctor";
            inst fn add_newScoreWasAddedToLeaderboardEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardType>>);
            inst fn remove_newScoreWasAddedToLeaderboardEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardType>>);
        }
    }
}
#[cfg(feature = "cordl_class_LocalLeaderboardsModel+LeaderboardData")]
cordl_type! {
    #[il2cpp("", "LocalLeaderboardsModel/LeaderboardData", feature = "LocalLeaderboardsModel+LeaderboardData")]
    class LocalLeaderboardsModel_LeaderboardData: __il::Il2CppObject {
        fields {
            pub _leaderboardId: __il::Gc<__il::Il2CppString>,
            pub _scores: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LocalLeaderboardsModel_ScoreData>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LocalLeaderboardsModel+LeaderboardType")]
cordl_type! {
    #[il2cpp("", "LocalLeaderboardsModel/LeaderboardType")]
    enum LocalLeaderboardsModel_LeaderboardType: i32 {
        AllTime = 0i32,
        Daily = 1i32,
    }
}
#[cfg(feature = "cordl_class_LocalLeaderboardsModel+SavedLeaderboardsData")]
cordl_type! {
    #[il2cpp("", "LocalLeaderboardsModel/SavedLeaderboardsData", feature = "LocalLeaderboardsModel+SavedLeaderboardsData")]
    class LocalLeaderboardsModel_SavedLeaderboardsData: __il::Il2CppObject {
        fields {
            pub _leaderboardsData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardData>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LocalLeaderboardsModel+ScoreData")]
cordl_type! {
    #[il2cpp("", "LocalLeaderboardsModel/ScoreData", feature = "LocalLeaderboardsModel+ScoreData")]
    class LocalLeaderboardsModel_ScoreData: __il::Il2CppObject {
        fields {
            pub _score: i32,
            pub _playerName: __il::Gc<__il::Il2CppString>,
            pub _fullCombo: bool,
            pub _timestamp: i64,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
