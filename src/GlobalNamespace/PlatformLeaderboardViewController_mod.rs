use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlatformLeaderboardViewController")]
cordl_type! {
    #[il2cpp("", "PlatformLeaderboardViewController", feature = "PlatformLeaderboardViewController")]
    class PlatformLeaderboardViewController: crate::GlobalNamespace::LeaderboardViewController {
        fields {
            pub _leaderboardTableView: __il::Gc<crate::GlobalNamespace::LeaderboardTableView>,
            pub _scopeSegmentedControl: __il::Gc<crate::HMUI::IconSegmentedControl>,
            pub _loadingControl: __il::Gc<crate::GlobalNamespace::LoadingControl>,
            pub _globalLeaderboardIcon: __il::Gc<crate::UnityEngine::Sprite>,
            pub _aroundPlayerLeaderboardIcon: __il::Gc<crate::UnityEngine::Sprite>,
            pub _friendsLeaderboardIcon: __il::Gc<crate::UnityEngine::Sprite>,
            pub _levelStatsView: __il::Gc<crate::GlobalNamespace::LevelStatsView>,
            pub _leaderboardsModel: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _beatLeaderboards: __il::Gc<crate::BeatSaber::Main::Leaderboards::BeatLeaderboards>,
            pub _getScoresAsyncRequest: __il::Gc<crate::GlobalNamespace::HMAsyncRequest>,
            pub _scores: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LeaderboardTableView_ScoreData>>>,
            pub _playerScorePos: __il::Gc<__il::Il2CppArray<i32>>,
            pub _beatmapKey: crate::GlobalNamespace::BeatmapKey,
            pub _gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
            pub _refreshIsNeeded: bool,
            pub _refreshBeatLeaderboards: bool,
            pub _hasScoresData: bool,
            pub _scoreScopes: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::PlatformLeaderboardsModel_ScoresScope>>,
        }
        consts {
            kMaxLeaderboardResults: i32 = 10i32;
        }
        methods {
            inst fn ClearContent();
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleDidPressRefreshButton();
            inst fn HandleGameplayModifiersDidChange();
            inst fn HandleLeaderboardsResultsReturned(result: crate::GlobalNamespace::PlatformLeaderboardsModel_GetScoresResult, scores: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel_LeaderboardScore>>>, playerScoreIndex: i32);
            inst fn HandlePlatformLeaderboardsModelAllScoresDidUpload();
            inst fn HandleScopeSegmentedControlDidSelectCell(segmentedControl: __il::Gc<crate::HMUI::SegmentedControl>, cellNumber: i32);
            ctor fn New();
            virtual(4) fn OnDestroy();
            inst fn Refresh(showLoadingIndicator: bool, clear: bool);
            inst fn RefreshAsync(showLoadingIndicator: bool, clear: bool) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn RefreshBeatLeaderboards();
            inst fn RefreshDelayed(showLoadingIndicator: bool, clear: bool) -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(13) fn RefreshLevelStats();
            inst fn ScopeScopeIndexToScoreScope(scoreScopeIndex: i32) -> crate::GlobalNamespace::PlatformLeaderboardsModel_ScoresScope;
            inst fn ScoreScopeToScoreScopeIndex(scoresScope: crate::GlobalNamespace::PlatformLeaderboardsModel_ScoresScope) -> i32;
            virtual(12) fn SetData(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>);
            inst fn _RefreshBeatLeaderboards_b__38_0() -> __il::Gc<crate::System::Threading::Tasks::Task> = "<RefreshBeatLeaderboards>b__38_0";
            inst fn _RefreshBeatLeaderboards_b__38_1() -> __il::Gc<crate::System::Threading::Tasks::Task> = "<RefreshBeatLeaderboards>b__38_1";
            inst fn _RefreshBeatLeaderboards_b__38_2() -> __il::Gc<crate::System::Threading::Tasks::Task> = "<RefreshBeatLeaderboards>b__38_2";
            inst fn _ctor() = ".ctor";
            inst fn get_leaderboardsModel() -> __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel>;
        }
    }
}
