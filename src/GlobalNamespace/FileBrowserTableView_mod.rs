use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FileBrowserTableView")]
cordl_type! {
    #[il2cpp("", "FileBrowserTableView", feature = "FileBrowserTableView")]
    class FileBrowserTableView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::HMUI::TableView_IDataSource,
        }
        fields {
            pub _tableView: __il::Gc<crate::HMUI::TableView>,
            pub _cellPrefab: __il::Gc<crate::GlobalNamespace::FileBrowserTableCell>,
            pub _cellHeight: f32,
            pub didSelectRow: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::FileBrowserTableView>, __il::Gc<crate::GlobalNamespace::FileBrowserItem>>>,
            pub _items: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::FileBrowserItem>>>,
        }
        consts {
            kCellIdentifier: &'static str = "Cell";
        }
        methods {
            inst fn CellForIdx(tableView: __il::Gc<crate::HMUI::TableView>, row: i32) -> __il::Gc<crate::HMUI::TableCell>;
            inst fn CellSize(idx: i32) -> f32;
            inst fn ClearSelection(animated: bool, scrollToRow0: bool);
            inst fn HandleDidSelectRowEvent(tableView: __il::Gc<crate::HMUI::TableView>, row: i32);
            inst fn Init(items: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::FileBrowserItem>>>);
            ctor fn New();
            inst fn NumberOfCells() -> i32;
            inst fn SelectAndScrollRow(row: i32);
            inst fn SelectAndScrollRowToItemWithPath(folderPath: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn SetItems(items: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::FileBrowserItem>>>);
            inst fn _ctor() = ".ctor";
            inst fn add_didSelectRow(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::FileBrowserTableView>, __il::Gc<crate::GlobalNamespace::FileBrowserItem>>>);
            inst fn remove_didSelectRow(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::FileBrowserTableView>, __il::Gc<crate::GlobalNamespace::FileBrowserItem>>>);
        }
    }
}
