use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+TableCell")]
cordl_type! {
    #[il2cpp("HMUI", "TableCell", feature = "HMUI+TableCell")]
    class TableCell: crate::HMUI::SelectableCell, fields_at = 0x64, marker = UnityObject {
        fields {
            pub _idx_k__BackingField: i32,
            pub _reuseIdentifier: __il::Gc<__il::Il2CppString>,
            pub _tableCellOwner: __il::Gc<crate::HMUI::ITableCellOwner>,
        }
        methods {
            virtual(21) fn InternalToggle();
            inst fn MoveIdx(offset: i32);
            ctor fn New();
            virtual(28) fn TableViewSetup(tableCellOwner: __il::Gc<crate::HMUI::ITableCellOwner>, idx: i32);
            virtual(29) fn WasPreparedForReuse();
            inst fn __WasPreparedForReuse();
            inst fn _ctor() = ".ctor";
            inst fn get_idx() -> i32;
            inst fn get_reuseIdentifier() -> __il::Gc<__il::Il2CppString>;
            inst fn get_tableCellOwner() -> __il::Gc<crate::HMUI::ITableCellOwner>;
            inst fn set_idx(value: i32);
            inst fn set_reuseIdentifier(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
