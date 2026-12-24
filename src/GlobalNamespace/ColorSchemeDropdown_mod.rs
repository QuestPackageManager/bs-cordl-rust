use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorSchemeDropdown")]
cordl_type! {
    #[il2cpp("", "ColorSchemeDropdown", feature = "ColorSchemeDropdown")]
    class ColorSchemeDropdown: crate::HMUI::DropdownWithTableView, marker = UnityObject {
        implements {
            crate::HMUI::TableView_IDataSource,
        }
        fields {
            pub _text: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _colorSchemeView: __il::Gc<crate::GlobalNamespace::ColorSchemeView>,
            pub _cellPrefab: __il::Gc<crate::GlobalNamespace::ColorSchemeTableCell>,
            pub _cellReuseIdentifier: __il::Gc<__il::Il2CppString>,
            pub _cellSize: f32,
            pub _colorSchemes: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::ColorScheme>>>,
            pub _initialized: bool,
        }
        methods {
            inst fn CellForIdx(tableView: __il::Gc<crate::HMUI::TableView>, idx: i32) -> __il::Gc<crate::HMUI::TableCell>;
            inst fn CellSize(idx: i32) -> f32;
            inst fn HandleDidSelectCellWithIdx(dropdownWithTableView: __il::Gc<crate::HMUI::DropdownWithTableView>, idx: i32);
            inst fn Init(initTableViewDataSource: __il::Gc<crate::HMUI::TableView_IDataSource>);
            inst fn LazyInit();
            ctor fn New();
            inst fn NumberOfCells() -> i32;
            virtual(6) fn OnDestroy();
            inst fn RefreshUI(colorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>);
            virtual(4) fn SelectCellWithIdx(idx: i32);
            inst fn SetData(colorSchemes: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::ColorScheme>>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
