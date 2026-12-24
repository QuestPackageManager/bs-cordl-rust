use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerStatisticsViewController")]
cordl_type! {
    #[il2cpp("", "PlayerStatisticsViewController", feature = "PlayerStatisticsViewController")]
    class PlayerStatisticsViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _statsScopeSegmentedControl: __il::Gc<crate::HMUI::TextSegmentedControl>,
            pub _playedLevelsCountText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _clearedLevelsCountText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _failedLevelsCountText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _timePlayedText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _goodCutsCountText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _badCutsCountCountText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _missedCountText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _totalScoreText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _fullComboCountText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _handDistanceTravelledText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _statsScopeDatas: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::PlayerStatisticsViewController_StatsScopeData>>,
        }
        consts {
            kButtonMultiplayerLocalizationKey: &'static str = "BUTTON_MULTIPLAYER";
            kStatsAllLocalizationKey: &'static str = "STATS_ALL";
        }
        types {
            #[cfg(feature = "PlayerStatisticsViewController+StatsScopeData")]
            pub StatsScopeData = crate::GlobalNamespace::PlayerStatisticsViewController_StatsScopeData;
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleStatsScopeSegmentedControlDidSelectCell(segmentedControl: __il::Gc<crate::HMUI::SegmentedControl>, cellIdx: i32);
            ctor fn New();
            inst fn UpdateView(playerOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>);
            inst fn _DidActivate_b__16_0() -> __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData> = "<DidActivate>b__16_0";
            inst fn _DidActivate_b__16_1() -> __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData> = "<DidActivate>b__16_1";
            inst fn _DidActivate_b__16_2() -> __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData> = "<DidActivate>b__16_2";
            inst fn _DidActivate_b__16_3() -> __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData> = "<DidActivate>b__16_3";
            inst fn _DidActivate_b__16_4() -> __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData> = "<DidActivate>b__16_4";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlayerStatisticsViewController+StatsScopeData")]
cordl_type! {
    #[il2cpp("", "PlayerStatisticsViewController/StatsScopeData", feature = "PlayerStatisticsViewController+StatsScopeData")]
    struct PlayerStatisticsViewController_StatsScopeData {
        fields {
            pub _text_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _playerOverallStatsDataFunc_k__BackingField: __il::Gc<crate::System::Func_1<__il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>>>,
        }
        methods {
            inst fn _ctor(text: __il::Gc<__il::Il2CppString>, playerOverallStatsDataFunc: __il::Gc<crate::System::Func_1<__il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>>>) = ".ctor";
            inst fn get_playerOverallStatsDataFunc() -> __il::Gc<crate::System::Func_1<__il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>>>;
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn set_playerOverallStatsDataFunc(value: __il::Gc<crate::System::Func_1<__il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>>>);
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
