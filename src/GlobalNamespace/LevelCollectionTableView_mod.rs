use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelCollectionTableView")]
cordl_type! {
    #[il2cpp("", "LevelCollectionTableView", feature = "LevelCollectionTableView")]
    class LevelCollectionTableView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::HMUI::TableView_IDataSource,
        }
        fields {
            pub _tableView: __il::Gc<crate::HMUI::TableView>,
            pub _alphabetScrollbar: __il::Gc<crate::HMUI::AlphabetScrollbar>,
            pub _levelCellPrefab: __il::Gc<crate::GlobalNamespace::LevelListTableCell>,
            pub _levelCellsReuseIdentifier: __il::Gc<__il::Il2CppString>,
            pub _packCellPrefab: __il::Gc<crate::GlobalNamespace::LevelPackHeaderTableCell>,
            pub _packCellsReuseIdentifier: __il::Gc<__il::Il2CppString>,
            pub _cellHeight: f32,
            pub _additionalContentModel: __il::Gc<crate::GlobalNamespace::IAdditionalContentModel>,
            pub _entitlementModel: __il::Gc<crate::GlobalNamespace::IEntitlementModel>,
            pub _beatmapLevelsPromoModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsPromoModel>,
            pub didSelectLevelEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelCollectionTableView>, __il::Gc<crate::GlobalNamespace::BeatmapLevel>>>,
            pub didSelectHeaderEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelCollectionTableView>>>,
            pub _isInitialized: bool,
            pub _beatmapLevels: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>,
            pub _selectedRow: i32,
            pub _selectedBeatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
            pub _headerSprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub _headerText: __il::Gc<__il::Il2CppString>,
            pub _showLevelPackHeader: bool,
            pub _favoriteLevelIds: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn CancelAsyncOperations();
            inst fn CellForIdx(tableView: __il::Gc<crate::HMUI::TableView>, index: i32) -> __il::Gc<crate::HMUI::TableCell>;
            inst fn CellSize(idx: i32) -> f32;
            inst fn ClearSelection();
            inst fn HandleAdditionalContentModelDidInvalidateData();
            inst fn HandleDidSelectCellWithIndex(tableView: __il::Gc<crate::HMUI::TableView>, index: i32);
            inst fn Init_1() = "Init";
            inst fn Init_Il2CppString_Sprite0(headerText: __il::Gc<__il::Il2CppString>, headerSprite: __il::Gc<crate::UnityEngine::Sprite>) = "Init";
            ctor fn New();
            inst fn NumberOfCells() -> i32;
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn RefreshFavorites(favoriteLevelIds: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>);
            inst fn RefreshLevelsAvailability();
            inst fn ReloadCellsData();
            inst fn SelectLevel(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn SelectLevelPackHeaderCell();
            inst fn SetData(beatmapLevels: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>, favoriteLevelIds: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>, beatmapLevelsAreSorted: bool, sortBeatmapLevels: bool);
            inst fn UpdateScrollviewContentSize();
            inst fn _ctor() = ".ctor";
            inst fn add_didSelectHeaderEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelCollectionTableView>>>);
            inst fn add_didSelectLevelEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelCollectionTableView>, __il::Gc<crate::GlobalNamespace::BeatmapLevel>>>);
            inst fn remove_didSelectHeaderEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelCollectionTableView>>>);
            inst fn remove_didSelectLevelEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelCollectionTableView>, __il::Gc<crate::GlobalNamespace::BeatmapLevel>>>);
        }
    }
}
