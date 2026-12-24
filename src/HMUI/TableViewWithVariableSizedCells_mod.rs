use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+TableViewWithVariableSizedCells")]
cordl_type! {
    #[il2cpp("HMUI", "TableViewWithVariableSizedCells", feature = "HMUI+TableViewWithVariableSizedCells")]
    class TableViewWithVariableSizedCells: crate::HMUI::TableView, fields_at = 0xc4, marker = UnityObject {
        fields {
            pub _totalHeight: f32,
            pub _cachedCellSizes: __il::Gc<__il::Il2CppArray<f32>>,
            pub _cachedCumulativeCellSizes: __il::Gc<__il::Il2CppArray<f32>>,
        }
        methods {
            virtual(11) fn GetCellPosition(idx: i32) -> f32;
            virtual(10) fn GetCellSize(idx: i32) -> f32;
            virtual(9) fn GetMaxVisibleIdx() -> i32;
            virtual(8) fn GetMinVisibleIdx() -> i32;
            ctor fn New();
            virtual(13) fn UpdateCachedData();
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_contentSize() -> f32;
        }
    }
}
