use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+TableView")]
cordl_type! {
    #[il2cpp("HMUI", "TableView", feature = "HMUI+TableView")]
    class TableView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::HMUI::ITableCellOwner,
        }
        fields {
            pub _scrollView: __il::Gc<crate::HMUI::ScrollView>,
            pub _scrollToTopOnEnable: bool,
            pub _alignToCenter: bool,
            pub _spacing: f32,
            pub _padding: __il::Gc<crate::HMUI::FloatRectOffset>,
            pub _tableType: crate::HMUI::TableView_TableType,
            pub _selectionType: crate::HMUI::TableViewSelectionType,
            pub _canSelectSelectedCell: bool,
            pub _spawnCellsThatAreNotVisible: bool,
            pub _preallocatedCells: __il::Gc<__il::Il2CppArray<__il::Gc<crate::HMUI::TableView_CellsGroup>>>,
            pub didSelectCellWithIdxEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::TableView>, i32>>,
            pub didDeselectCellWithIdxEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::TableView>, i32>>,
            pub didReloadDataEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::HMUI::TableView>>>,
            pub didInsertCellsEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::HMUI::TableView>>>,
            pub didDeleteCellsEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::HMUI::TableView>>>,
            pub didChangeRectSizeEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::HMUI::TableView>>>,
            pub _contentTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _viewportTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _dataSource: __il::Gc<crate::HMUI::TableView_IDataSource>,
            pub _numberOfCells: i32,
            pub _cellSize: f32,
            pub _visibleCells: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::HMUI::TableCell>>>,
            pub _reusableCells: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::HMUI::TableCell>>>>>,
            pub _selectedCellIdxs: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>,
            pub _prevMinIdx: i32,
            pub _prevMaxIdx: i32,
            pub _isInitialized: bool,
            pub _refreshCellsOnEnable: bool,
        }
        consts {
            kFixedCellSizeIndex: i32 = -1i32;
        }
        types {
            #[cfg(feature = "HMUI+TableView+CellsGroup")]
            pub CellsGroup = crate::HMUI::TableView_CellsGroup;
            #[cfg(feature = "HMUI+TableView+IDataSource")]
            IDataSource = crate::HMUI::TableView_IDataSource;
            #[cfg(feature = "HMUI+TableView+ScrollPositionType")]
            pub ScrollPositionType = crate::HMUI::TableView_ScrollPositionType;
            #[cfg(feature = "HMUI+TableView+TableType")]
            pub TableType = crate::HMUI::TableView_TableType;
        }
        methods {
            inst fn AddCellToReusableCells(cell: __il::Gc<crate::HMUI::TableCell>);
            inst fn Awake();
            inst fn ChangeRectSize(axis: crate::UnityEngine::RectTransform_Axis, _cordl_size: f32);
            inst fn ClearHighlights();
            inst fn ClearSelection();
            inst fn DeleteCells(idx: i32, count: i32);
            inst fn DequeueReusableCellForIdentifier(identifier: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::HMUI::TableCell>;
            virtual(12) fn DidSelectCellWithIdx(idx: i32);
            inst fn GetCellAtIndex(index: i32) -> __il::Gc<crate::HMUI::TableCell>;
            virtual(11) fn GetCellPosition(idx: i32) -> f32;
            virtual(10) fn GetCellSize(idx: i32) -> f32;
            virtual(9) fn GetMaxVisibleIdx() -> i32;
            virtual(8) fn GetMinVisibleIdx() -> i32;
            inst fn GetVisibleCellsIdRange() -> __il::Gc<crate::System::Tuple_2<i32, i32>>;
            inst fn HandleCellSelectionDidChange(selectableCell: __il::Gc<crate::HMUI::SelectableCell>, transitionType: crate::HMUI::SelectableCell_TransitionType, changeOwner: __il::Gc<__il::Il2CppObject>);
            inst fn HandleScrollRectValueChanged(f: f32);
            inst fn Hide();
            inst fn InsertCells(idx: i32, count: i32);
            inst fn LayoutCellForIdx(cell: __il::Gc<crate::HMUI::TableCell>, idx: i32, offset: f32);
            inst fn LazyInit();
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnEnable();
            inst fn RefreshCells(forcedVisualsRefresh: bool, forcedContentRefresh: bool);
            inst fn RefreshCellsContent();
            inst fn RefreshContentSize();
            virtual(15) fn ReloadData();
            inst fn ReloadDataKeepingPosition();
            inst fn ScrollToCellWithIdx(idx: i32, scrollPositionType: crate::HMUI::TableView_ScrollPositionType, animated: bool);
            inst fn ScrollToPosition(position: f32, animated: bool);
            inst fn SelectCellWithIdx(idx: i32, callbackTable: bool);
            virtual(14) fn SetDataSource(newDataSource: __il::Gc<crate::HMUI::TableView_IDataSource>, reloadData: bool);
            inst fn Show();
            virtual(13) fn UpdateCachedData();
            inst fn _ctor() = ".ctor";
            inst fn add_didChangeRectSizeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::HMUI::TableView>>>);
            inst fn add_didDeleteCellsEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::HMUI::TableView>>>);
            inst fn add_didDeselectCellWithIdxEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::TableView>, i32>>);
            inst fn add_didInsertCellsEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::HMUI::TableView>>>);
            inst fn add_didReloadDataEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::HMUI::TableView>>>);
            inst fn add_didSelectCellWithIdxEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::TableView>, i32>>);
            inst fn get_canSelectSelectedCell() -> bool;
            inst fn get_cellSize() -> f32;
            virtual(7) fn get_contentSize() -> f32;
            inst fn get_contentTransform() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_dataSource() -> __il::Gc<crate::HMUI::TableView_IDataSource>;
            inst fn get_numberOfCells() -> i32;
            inst fn get_paddingEnd() -> f32;
            inst fn get_paddingStart() -> f32;
            inst fn get_scrollView() -> __il::Gc<crate::HMUI::ScrollView>;
            inst fn get_selectionType() -> crate::HMUI::TableViewSelectionType;
            inst fn get_spacing() -> f32;
            inst fn get_tableType() -> crate::HMUI::TableView_TableType;
            inst fn get_totalPadding() -> f32;
            inst fn get_viewportTransform() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_visibleCells() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::HMUI::TableCell>>>;
            inst fn remove_didChangeRectSizeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::HMUI::TableView>>>);
            inst fn remove_didDeleteCellsEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::HMUI::TableView>>>);
            inst fn remove_didDeselectCellWithIdxEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::TableView>, i32>>);
            inst fn remove_didInsertCellsEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::HMUI::TableView>>>);
            inst fn remove_didReloadDataEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::HMUI::TableView>>>);
            inst fn remove_didSelectCellWithIdxEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::TableView>, i32>>);
            inst fn set_selectionType(value: crate::HMUI::TableViewSelectionType);
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+TableView+CellsGroup")]
cordl_type! {
    #[il2cpp("HMUI", "TableView/CellsGroup", feature = "HMUI+TableView+CellsGroup")]
    class TableView_CellsGroup: __il::Il2CppObject {
        fields {
            pub _reuseIdentifier: __il::Gc<__il::Il2CppString>,
            pub _cells: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::HMUI::TableCell>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_cells() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::HMUI::TableCell>>>;
            inst fn get_reuseIdentifier() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+TableView+IDataSource")]
cordl_type! {
    #[il2cpp("HMUI", "TableView/IDataSource", feature = "HMUI+TableView+IDataSource")]
    interface TableView_IDataSource, contract = TableView_IDataSource_Methods {
        methods {
            virtual(2) fn CellForIdx(tableView: __il::Gc<crate::HMUI::TableView>, idx: i32) -> __il::Gc<crate::HMUI::TableCell>;
            virtual(0) fn CellSize(idx: i32) -> f32;
            virtual(1) fn NumberOfCells() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+TableView+ScrollPositionType")]
cordl_type! {
    #[il2cpp("HMUI", "TableView/ScrollPositionType")]
    enum TableView_ScrollPositionType: i32 {
        Beginning = 0i32,
        Center = 1i32,
        End = 2i32,
    }
}
#[cfg(feature = "cordl_class_HMUI+TableView+TableType")]
cordl_type! {
    #[il2cpp("HMUI", "TableView/TableType")]
    enum TableView_TableType: i32 {
        Horizontal = 1i32,
        Vertical = 0i32,
    }
}
