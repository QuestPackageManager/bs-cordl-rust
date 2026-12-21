use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataKey")]
cordl_type! {
    #[il2cpp("System.Data", "DataKey", feature = "System+Data+DataKey")]
    struct DataKey {
        fields {
            pub _columns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>,
        }
        methods {
            inst fn CheckState();
            inst fn ColumnsEqual_DataKey0(key: crate::System::Data::DataKey) -> bool = "ColumnsEqual";
            static fn ColumnsEqual_Il2CppArray_Il2CppArray1(column1: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>, column2: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>) -> bool = "ColumnsEqual";
            inst fn ContainsColumn(column: __il::Gc<crate::System::Data::DataColumn>) -> bool;
            inst fn Equals_DataKey1(value: crate::System::Data::DataKey) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn GetColumnNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetIndexDesc() -> __il::Gc<__il::Il2CppArray<crate::System::Data::IndexField>>;
            inst fn GetKeyValues(record: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            inst fn GetSortIndex_0() -> __il::Gc<crate::System::Data::Index> = "GetSortIndex";
            inst fn GetSortIndex_DataViewRowState1(recordStates: crate::System::Data::DataViewRowState) -> __il::Gc<crate::System::Data::Index> = "GetSortIndex";
            inst fn RecordsEqual(record1: i32, record2: i32) -> bool;
            inst fn ToArray() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>;
            inst fn _ctor(columns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>, copyColumns: bool) = ".ctor";
            inst fn get_ColumnsReference() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>;
            inst fn get_HasValue() -> bool;
            inst fn get_Table() -> __il::Gc<crate::System::Data::DataTable>;
        }
    }
}
