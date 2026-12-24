use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+SimpleTextDropdown")]
cordl_type! {
    #[il2cpp("HMUI", "SimpleTextDropdown", feature = "HMUI+SimpleTextDropdown")]
    class SimpleTextDropdown: crate::HMUI::DropdownWithTableView, marker = UnityObject {
        implements {
            crate::HMUI::TableView_IDataSource,
        }
        fields {
            pub _text: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _cellPrefab: __il::Gc<crate::GlobalNamespace::SimpleTextTableCell>,
            pub _cellSize: f32,
            pub _texts: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>,
            pub _initialized: bool,
        }
        consts {
            kCellReuseIdentifier: &'static str = "Cell";
        }
        methods {
            inst fn CellForIdx(tableView: __il::Gc<crate::HMUI::TableView>, idx: i32) -> __il::Gc<crate::HMUI::TableCell>;
            inst fn CellSize(idx: i32) -> f32;
            inst fn HandleDidSelectCellWithIdx(dropdownWithTableView: __il::Gc<crate::HMUI::DropdownWithTableView>, idx: i32);
            inst fn LazyInit();
            ctor fn New();
            inst fn NumberOfCells() -> i32;
            virtual(6) fn OnDestroy();
            virtual(4) fn SelectCellWithIdx(idx: i32);
            inst fn SetTexts(texts: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
