use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+RecordManager")]
cordl_type! {
    #[il2cpp("System.Data", "RecordManager", feature = "System+Data+RecordManager")]
    class RecordManager: __il::Il2CppObject {
        fields {
            pub _table: __il::Gc<crate::System::Data::DataTable>,
            pub _lastFreeRecord: i32,
            pub _minimumCapacity: i32,
            pub _recordCapacity: i32,
            pub _freeRecordList: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub _rows: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataRow>>>,
        }
        methods {
            inst fn Clear(clearAll: bool);
            inst fn CopyRecord(src: __il::Gc<crate::System::Data::DataTable>, record: i32, copy: i32) -> i32;
            inst fn FreeRecord(record: __il::ByRefMut<i32>);
            inst fn GrowRecordCapacity();
            inst fn ImportRecord(src: __il::Gc<crate::System::Data::DataTable>, record: i32) -> i32;
            ctor fn New(table: __il::Gc<crate::System::Data::DataTable>);
            static fn NewCapacity(capacity: i32) -> i32;
            inst fn NewRecordBase() -> i32;
            inst fn NormalizedMinimumCapacity(capacity: i32) -> i32;
            inst fn SetRowCache(newRows: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataRow>>>);
            inst fn _ctor(table: __il::Gc<crate::System::Data::DataTable>) = ".ctor";
            inst fn get_Item(record: i32) -> __il::Gc<crate::System::Data::DataRow>;
            inst fn get_LastFreeRecord() -> i32;
            inst fn get_MinimumCapacity() -> i32;
            inst fn get_RecordCapacity() -> i32;
            inst fn set_Item(record: i32, value: __il::Gc<crate::System::Data::DataRow>);
            inst fn set_MinimumCapacity(value: i32);
            inst fn set_RecordCapacity(value: i32);
        }
    }
}
