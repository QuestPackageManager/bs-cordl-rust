use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TableViewWithDetailCell")]
cordl_type! {
    #[il2cpp("", "TableViewWithDetailCell", feature = "TableViewWithDetailCell")]
    class TableViewWithDetailCell: crate::HMUI::TableView, marker = UnityObject {
        implements {
            crate::HMUI::TableView_IDataSource,
        }
        fields {
            pub didSelectContentCellEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::TableViewWithDetailCell>, i32>>,
            pub didDeselectContentCellEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::TableViewWithDetailCell>, i32>>,
            pub _dataSource: __il::Gc<crate::GlobalNamespace::TableViewWithDetailCell_IDataSource>,
            pub _selectedId: i32,
        }
        types {
            #[cfg(feature = "TableViewWithDetailCell+IDataSource")]
            IDataSource = crate::GlobalNamespace::TableViewWithDetailCell_IDataSource;
        }
        methods {
            inst fn CellForIdx(tableView: __il::Gc<crate::HMUI::TableView>, idx: i32) -> __il::Gc<crate::HMUI::TableCell>;
            inst fn CellSize(idx: i32) -> f32;
            virtual(12) fn DidSelectCellWithIdx(idx: i32);
            ctor fn New();
            inst fn NumberOfCells() -> i32;
            virtual(15) fn ReloadData_0() = "ReloadData";
            inst fn ReloadData_i32_1(currentNewIndex: i32) = "ReloadData";
            inst fn _ctor() = ".ctor";
            inst fn add_didDeselectContentCellEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::TableViewWithDetailCell>, i32>>);
            inst fn add_didSelectContentCellEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::TableViewWithDetailCell>, i32>>);
            inst fn get_dataSource() -> __il::Gc<crate::GlobalNamespace::TableViewWithDetailCell_IDataSource>;
            inst fn remove_didDeselectContentCellEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::TableViewWithDetailCell>, i32>>);
            inst fn remove_didSelectContentCellEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::TableViewWithDetailCell>, i32>>);
            inst fn set_dataSource(value: __il::Gc<crate::GlobalNamespace::TableViewWithDetailCell_IDataSource>);
        }
    }
}
#[cfg(feature = "cordl_class_TableViewWithDetailCell+IDataSource")]
cordl_type! {
    #[il2cpp("", "TableViewWithDetailCell/IDataSource", feature = "TableViewWithDetailCell+IDataSource")]
    interface TableViewWithDetailCell_IDataSource, contract = TableViewWithDetailCell_IDataSource_Methods {
        methods {
            virtual(2) fn CellForContent(tableView: __il::Gc<crate::GlobalNamespace::TableViewWithDetailCell>, idx: i32, detailOpened: bool) -> __il::Gc<crate::HMUI::TableCell>;
            virtual(3) fn CellForDetail(tableView: __il::Gc<crate::GlobalNamespace::TableViewWithDetailCell>, contentIdx: i32) -> __il::Gc<crate::HMUI::TableCell>;
            virtual(0) fn CellSize() -> f32;
            virtual(1) fn NumberOfCells() -> i32;
        }
    }
}
