use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LocalLeaderboardViewController")]
cordl_type! {
    #[il2cpp("", "LocalLeaderboardViewController", feature = "LocalLeaderboardViewController")]
    class LocalLeaderboardViewController: crate::GlobalNamespace::LeaderboardViewController, marker = UnityObject {
        fields {
            pub _maxNumberOfCells: i32,
            pub _leaderboardTableView: __il::Gc<crate::GlobalNamespace::LocalLeaderboardTableView>,
            pub _clearLeaderboardsWrapper: __il::Gc<crate::UnityEngine::GameObject>,
            pub _clearLeaderboardsButton: __il::Gc<crate::HMUI::NoTransitionsButton>,
            pub _scopeSegmentedControl: __il::Gc<crate::HMUI::IconSegmentedControl>,
            pub _allTimeLeaderboardIcon: __il::Gc<crate::UnityEngine::Sprite>,
            pub _todayLeaderboardIcon: __il::Gc<crate::UnityEngine::Sprite>,
            pub _clearLeaderboardIcon: __il::Gc<crate::UnityEngine::Sprite>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _localLeaderboardsModel: __il::Gc<crate::GlobalNamespace::LocalLeaderboardsModel>,
            pub _beatmapKey: crate::GlobalNamespace::BeatmapKey,
            pub _refreshIsNeeded: bool,
            pub _enableClear: bool,
        }
        methods {
            inst fn ClearLeaderboardsAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleNewScoreWasAddedToLeaderboard(leaderboardID: __il::Gc<__il::Il2CppString>, leaderboardType: crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardType);
            inst fn HandleScopeSegmentedControlDidSelectCell(segmentedControl: __il::Gc<crate::HMUI::SegmentedControl>, cellNumber: i32);
            ctor fn New();
            virtual(4) fn OnDestroy();
            inst fn OnDisable();
            inst fn Refresh();
            inst fn RefreshScopeSegmentedControl();
            inst fn SetContent(leaderboardID: __il::Gc<__il::Il2CppString>, leaderboardType: crate::GlobalNamespace::LocalLeaderboardsModel_LeaderboardType);
            virtual(12) fn SetData(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>);
            inst fn Setup(enableClear: bool);
            inst fn _DidActivate_b__19_0() = "<DidActivate>b__19_0";
            inst fn _ctor() = ".ctor";
            inst fn get_leaderboardsModel() -> __il::Gc<crate::GlobalNamespace::LocalLeaderboardsModel>;
        }
    }
}
