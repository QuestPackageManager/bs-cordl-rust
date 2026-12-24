use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TableCellWithSeparator")]
cordl_type! {
    #[il2cpp("", "TableCellWithSeparator", feature = "TableCellWithSeparator")]
    class TableCellWithSeparator: crate::HMUI::TableCell, marker = UnityObject {
        fields {
            pub _separator: __il::Gc<crate::UnityEngine::GameObject>,
        }
        methods {
            ctor fn New();
            virtual(28) fn TableViewSetup(tableCellOwner: __il::Gc<crate::HMUI::ITableCellOwner>, idx: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
