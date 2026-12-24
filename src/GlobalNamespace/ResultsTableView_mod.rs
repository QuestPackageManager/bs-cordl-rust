use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ResultsTableView")]
cordl_type! {
    #[il2cpp("", "ResultsTableView", feature = "ResultsTableView")]
    class ResultsTableView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::HMUI::TableView_IDataSource,
        }
        fields {
            pub _tableView: __il::Gc<crate::HMUI::TableView>,
            pub _cellPrefab: __il::Gc<crate::GlobalNamespace::ResultsTableCell>,
            pub _rowHeight: f32,
            pub _dataList: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::MultiplayerPlayerResultsData>>>,
        }
        consts {
            kCellIdentifier: &'static str = "Cell";
        }
        methods {
            inst fn CellForIdx(tableView: __il::Gc<crate::HMUI::TableView>, idx: i32) -> __il::Gc<crate::HMUI::TableCell>;
            inst fn CellSize(idx: i32) -> f32;
            ctor fn New();
            inst fn NumberOfCells() -> i32;
            inst fn SetData(dataList: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::MultiplayerPlayerResultsData>>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
