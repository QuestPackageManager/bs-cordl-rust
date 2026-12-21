use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataRowCollection")]
cordl_type! {
    #[il2cpp("System.Data", "DataRowCollection", feature = "System+Data+DataRowCollection")]
    class DataRowCollection: crate::System::Data::InternalDataCollectionBase {
        fields {
            pub _table: __il::Gc<crate::System::Data::DataTable>,
            pub _list: __il::Gc<crate::System::Data::DataRowCollection_DataRowTree>,
            pub _nullInList: i32,
        }
        types {
            #[cfg(feature = "System+Data+DataRowCollection+DataRowTree")]
            pub DataRowTree = crate::System::Data::DataRowCollection_DataRowTree;
        }
        methods {
            inst fn Add(row: __il::Gc<crate::System::Data::DataRow>);
            inst fn AddWithColumnEvents(values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<crate::System::Data::DataRow>;
            inst fn ArrayAdd(row: __il::Gc<crate::System::Data::DataRow>);
            inst fn ArrayClear();
            inst fn ArrayInsert(row: __il::Gc<crate::System::Data::DataRow>, pos: i32);
            inst fn ArrayRemove(row: __il::Gc<crate::System::Data::DataRow>);
            virtual(10) fn CopyTo_Array0(ar: __il::Gc<crate::System::Array>, index: i32) = "CopyTo";
            inst fn CopyTo_Il2CppArray1(array: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataRow>>>, index: i32) = "CopyTo";
            inst fn DiffInsertAt(row: __il::Gc<crate::System::Data::DataRow>, pos: i32);
            virtual(11) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn IndexOf(row: __il::Gc<crate::System::Data::DataRow>) -> i32;
            ctor fn New(table: __il::Gc<crate::System::Data::DataTable>);
            inst fn _ctor(table: __il::Gc<crate::System::Data::DataTable>) = ".ctor";
            virtual(9) fn get_Count() -> i32;
            inst fn get_Item(index: i32) -> __il::Gc<crate::System::Data::DataRow>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Data+DataRowCollection+DataRowTree")]
cordl_type! {
    #[il2cpp("System.Data", "DataRowCollection/DataRowTree", feature = "System+Data+DataRowCollection+DataRowTree")]
    class DataRowCollection_DataRowTree: crate::System::Data::RBTree_1<__il::Gc<crate::System::Data::DataRow>> {
        methods {
            virtual(5) fn CompareNode(record1: __il::Gc<crate::System::Data::DataRow>, record2: __il::Gc<crate::System::Data::DataRow>) -> i32;
            virtual(6) fn CompareSateliteTreeNode(record1: __il::Gc<crate::System::Data::DataRow>, record2: __il::Gc<crate::System::Data::DataRow>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
