use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnumTableViewDataSource_1")]
cordl_type! {
    #[il2cpp("", "EnumTableViewDataSource`1", feature = "EnumTableViewDataSource_1")]
    class EnumTableViewDataSource_1<T>: crate::UnityEngine::MonoBehaviour, contract = EnumTableViewDataSource_1_Methods, marker = UnityObject {
        implements {
            crate::HMUI::TableView_IDataSource,
        }
        fields {
            pub _cellPrefab: __il::Gc<crate::GlobalNamespace::TextOnlyTableCell>,
            pub _cellHeight: f32,
            pub _values: __il::Gc<__il::Il2CppArray<T>>,
        }
        consts {
            kCellReuseIdentifier: &'static str = "Cell";
        }
        methods {
            inst fn CellForIdx(tableView: __il::Gc<crate::HMUI::TableView>, idx: i32) -> __il::Gc<crate::HMUI::TableCell>;
            inst fn CellSize(idx: i32) -> f32;
            inst fn GetIdForValue(value: T) -> i32;
            inst fn GetLabelForId(id: i32) -> __il::Gc<__il::Il2CppString>;
            abstract(7) fn GetLabelForValue(value: T) -> __il::Gc<__il::Il2CppString>;
            inst fn GetValueForId(id: i32) -> T;
            ctor fn New();
            inst fn NumberOfCells() -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
