use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ITableCellOwner")]
cordl_type! {
    #[il2cpp("HMUI", "ITableCellOwner", feature = "HMUI+ITableCellOwner")]
    interface ITableCellOwner, contract = ITableCellOwner_Methods {
        methods {
            virtual(1) fn get_canSelectSelectedCell() -> bool;
            virtual(2) fn get_numberOfCells() -> i32;
            virtual(0) fn get_selectionType() -> crate::HMUI::TableViewSelectionType;
        }
    }
}
