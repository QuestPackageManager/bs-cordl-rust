use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataTableCollection")]
cordl_type! {
    #[il2cpp("System.Data", "DataTableCollection", feature = "System+Data+DataTableCollection")]
    class DataTableCollection: crate::System::Data::InternalDataCollectionBase {
        fields {
            pub _dataSet: __il::Gc<crate::System::Data::DataSet>,
            pub _list: __il::Gc<crate::System::Collections::ArrayList>,
            pub _defaultNameIndex: i32,
            pub _delayedAddRangeTables: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataTable>>>,
            pub _onCollectionChangedDelegate: __il::Gc<crate::System::ComponentModel::CollectionChangeEventHandler>,
            pub _onCollectionChangingDelegate: __il::Gc<crate::System::ComponentModel::CollectionChangeEventHandler>,
            pub _objectID: i32,
        }
        methods {
            inst fn Add(table: __il::Gc<crate::System::Data::DataTable>);
            inst fn ArrayAdd(table: __il::Gc<crate::System::Data::DataTable>);
            inst fn AssignName() -> __il::Gc<__il::Il2CppString>;
            inst fn BaseAdd(table: __il::Gc<crate::System::Data::DataTable>);
            inst fn BaseGroupSwitch(oldArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataTable>>>, oldLength: i32, newArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataTable>>>, newLength: i32);
            inst fn BaseRemove(table: __il::Gc<crate::System::Data::DataTable>);
            inst fn CanRemove(table: __il::Gc<crate::System::Data::DataTable>, fThrowException: bool) -> bool;
            inst fn Clear();
            inst fn Contains_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> bool = "Contains";
            inst fn Contains_Il2CppString__cordl_bool__cordl_bool1(name: __il::Gc<__il::Il2CppString>, tableNamespace: __il::Gc<__il::Il2CppString>, checkProperty: bool, caseSensitive: bool) -> bool = "Contains";
            inst fn Contains__cordl_bool2(name: __il::Gc<__il::Il2CppString>, caseSensitive: bool) -> bool = "Contains";
            inst fn GetTable(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Data::DataTable>;
            inst fn GetTableSmart(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Data::DataTable>;
            inst fn IndexOf_DataTable0(table: __il::Gc<crate::System::Data::DataTable>) -> i32 = "IndexOf";
            inst fn IndexOf_Il2CppString1(tableName: __il::Gc<__il::Il2CppString>) -> i32 = "IndexOf";
            inst fn IndexOf_Il2CppString_Il2CppString__cordl_bool2(tableName: __il::Gc<__il::Il2CppString>, tableNamespace: __il::Gc<__il::Il2CppString>, chekforNull: bool) -> i32 = "IndexOf";
            inst fn InternalIndexOf_Il2CppString0(tableName: __il::Gc<__il::Il2CppString>) -> i32 = "InternalIndexOf";
            inst fn InternalIndexOf_Il2CppString1(tableName: __il::Gc<__il::Il2CppString>, tableNamespace: __il::Gc<__il::Il2CppString>) -> i32 = "InternalIndexOf";
            inst fn MakeName(index: i32) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(dataSet: __il::Gc<crate::System::Data::DataSet>);
            inst fn OnCollectionChanged(ccevent: __il::Gc<crate::System::ComponentModel::CollectionChangeEventArgs>);
            inst fn OnCollectionChanging(ccevent: __il::Gc<crate::System::ComponentModel::CollectionChangeEventArgs>);
            inst fn RegisterName(name: __il::Gc<__il::Il2CppString>, tbNamespace: __il::Gc<__il::Il2CppString>);
            inst fn Remove(table: __il::Gc<crate::System::Data::DataTable>);
            inst fn ReplaceFromInference(tableList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataTable>>>);
            inst fn UnregisterName(name: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(dataSet: __il::Gc<crate::System::Data::DataSet>) = ".ctor";
            inst fn get_Item_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Data::DataTable> = "get_Item";
            inst fn get_Item_Il2CppString_Il2CppString2(name: __il::Gc<__il::Il2CppString>, tableNamespace: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Data::DataTable> = "get_Item";
            inst fn get_Item_i32_0(index: i32) -> __il::Gc<crate::System::Data::DataTable> = "get_Item";
            virtual(12) fn get_List() -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn get_ObjectID() -> i32;
        }
    }
}
