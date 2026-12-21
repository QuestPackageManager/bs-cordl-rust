use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapCharacteristicsTableView")]
cordl_type! {
    #[il2cpp("", "BeatmapCharacteristicsTableView", feature = "BeatmapCharacteristicsTableView")]
    class BeatmapCharacteristicsTableView: crate::UnityEngine::MonoBehaviour {
        implements {
            crate::HMUI::TableView_IDataSource,
        }
        fields {
            pub _tableView: __il::Gc<crate::HMUI::TableView>,
            pub _cellPrefab: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicTableCell>,
            pub _cellReuseIdentifier: __il::Gc<__il::Il2CppString>,
            pub _cellWidth: f32,
            pub didSelectCharacteristic: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>,
            pub _beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>,
            pub _isInitialized: bool,
            pub _selectedColumn: i32,
        }
        methods {
            inst fn CellForIdx(tableView: __il::Gc<crate::HMUI::TableView>, idx: i32) -> __il::Gc<crate::HMUI::TableCell>;
            inst fn CellSize(idx: i32) -> f32;
            inst fn HandleAdditionalContentModelDidInvalidateData();
            inst fn HandleDidSelectColumnEvent(tableView: __il::Gc<crate::HMUI::TableView>, column: i32);
            inst fn Init();
            ctor fn New();
            inst fn NumberOfCells() -> i32;
            inst fn OnDestroy();
            inst fn SelectCellWithIdx(idx: i32);
            inst fn SetData(beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>);
            inst fn _ctor() = ".ctor";
            inst fn add_didSelectCharacteristic(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>);
            inst fn remove_didSelectCharacteristic(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>);
        }
    }
}
