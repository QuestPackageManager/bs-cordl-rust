use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LeaderboardTableView")]
cordl_type! {
    #[il2cpp("", "LeaderboardTableView", feature = "LeaderboardTableView")]
    class LeaderboardTableView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::HMUI::TableView_IDataSource,
        }
        fields {
            pub _cellPrefab: __il::Gc<crate::GlobalNamespace::LeaderboardTableCell>,
            pub _tableView: __il::Gc<crate::HMUI::TableView>,
            pub _rowHeight: f32,
            pub _scores: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LeaderboardTableView_ScoreData>>>,
            pub _specialScorePos: i32,
        }
        consts {
            kCellIdentifier: &'static str = "Cell";
        }
        types {
            #[cfg(feature = "LeaderboardTableView+ScoreData")]
            pub ScoreData = crate::GlobalNamespace::LeaderboardTableView_ScoreData;
        }
        methods {
            inst fn CellForIdx(tableView: __il::Gc<crate::HMUI::TableView>, row: i32) -> __il::Gc<crate::HMUI::TableCell>;
            inst fn CellSize(idx: i32) -> f32;
            ctor fn New();
            inst fn NumberOfCells() -> i32;
            inst fn SetScores(scores: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LeaderboardTableView_ScoreData>>>, specialScorePos: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LeaderboardTableView+ScoreData")]
cordl_type! {
    #[il2cpp("", "LeaderboardTableView/ScoreData", feature = "LeaderboardTableView+ScoreData")]
    class LeaderboardTableView_ScoreData: __il::Il2CppObject {
        fields {
            pub _score_k__BackingField: i32,
            pub _playerName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _rank_k__BackingField: i32,
            pub _fullCombo_k__BackingField: bool,
        }
        methods {
            ctor fn New(score: i32, playerName: __il::Gc<__il::Il2CppString>, rank: i32, fullCombo: bool);
            inst fn _ctor(score: i32, playerName: __il::Gc<__il::Il2CppString>, rank: i32, fullCombo: bool) = ".ctor";
            inst fn get_fullCombo() -> bool;
            inst fn get_playerName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_rank() -> i32;
            inst fn get_score() -> i32;
            inst fn set_fullCombo(value: bool);
            inst fn set_playerName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_rank(value: i32);
            inst fn set_score(value: i32);
        }
    }
}
