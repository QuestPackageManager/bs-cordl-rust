use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataColumnCollection")]
cordl_type! {
    #[il2cpp("System.Data", "DataColumnCollection", feature = "System+Data+DataColumnCollection")]
    class DataColumnCollection: crate::System::Data::InternalDataCollectionBase {
        fields {
            pub _table: __il::Gc<crate::System::Data::DataTable>,
            pub _list: __il::Gc<crate::System::Collections::ArrayList>,
            pub _defaultNameIndex: i32,
            pub _delayedAddRangeColumns: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>,
            pub _columnFromName: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Data::DataColumn>>>,
            pub _fInClear: bool,
            pub _columnsImplementingIChangeTracking: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>,
            pub _nColumnsImplementingIChangeTracking: i32,
            pub _nColumnsImplementingIRevertibleChangeTracking: i32,
            pub CollectionChanged: __il::Gc<crate::System::ComponentModel::CollectionChangeEventHandler>,
            pub CollectionChanging: __il::Gc<crate::System::ComponentModel::CollectionChangeEventHandler>,
            pub ColumnPropertyChanged: __il::Gc<crate::System::ComponentModel::CollectionChangeEventHandler>,
        }
        methods {
            inst fn Add(column: __il::Gc<crate::System::Data::DataColumn>);
            inst fn AddAt(index: i32, column: __il::Gc<crate::System::Data::DataColumn>);
            inst fn AddColumnsImplementingIChangeTrackingList(dataColumn: __il::Gc<crate::System::Data::DataColumn>);
            inst fn ArrayAdd_DataColumn0(column: __il::Gc<crate::System::Data::DataColumn>) = "ArrayAdd";
            inst fn ArrayAdd_i32_DataColumn1(index: i32, column: __il::Gc<crate::System::Data::DataColumn>) = "ArrayAdd";
            inst fn ArrayRemove(column: __il::Gc<crate::System::Data::DataColumn>);
            inst fn AssignName() -> __il::Gc<__il::Il2CppString>;
            inst fn BaseAdd(column: __il::Gc<crate::System::Data::DataColumn>);
            inst fn BaseGroupSwitch(oldArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>, oldLength: i32, newArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>, newLength: i32);
            inst fn BaseRemove(column: __il::Gc<crate::System::Data::DataColumn>);
            inst fn CanRegisterName(name: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn CanRemove(column: __il::Gc<crate::System::Data::DataColumn>, fThrowException: bool) -> bool;
            inst fn CheckIChangeTracking(column: __il::Gc<crate::System::Data::DataColumn>);
            inst fn Clear();
            inst fn Contains_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> bool = "Contains";
            inst fn Contains__cordl_bool1(name: __il::Gc<__il::Il2CppString>, caseSensitive: bool) -> bool = "Contains";
            inst fn IndexOf(columnName: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn IndexOfCaseInsensitive(name: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn MakeName(index: i32) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(table: __il::Gc<crate::System::Data::DataTable>);
            inst fn OnCollectionChanged(ccevent: __il::Gc<crate::System::ComponentModel::CollectionChangeEventArgs>);
            inst fn OnCollectionChanging(ccevent: __il::Gc<crate::System::ComponentModel::CollectionChangeEventArgs>);
            inst fn OnColumnPropertyChanged(ccevent: __il::Gc<crate::System::ComponentModel::CollectionChangeEventArgs>);
            inst fn RegisterColumnName(name: __il::Gc<__il::Il2CppString>, column: __il::Gc<crate::System::Data::DataColumn>);
            inst fn Remove(column: __il::Gc<crate::System::Data::DataColumn>);
            inst fn RemoveColumnsImplementingIChangeTrackingList(dataColumn: __il::Gc<crate::System::Data::DataColumn>);
            inst fn UnregisterName(name: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(table: __il::Gc<crate::System::Data::DataTable>) = ".ctor";
            inst fn add_CollectionChanged(value: __il::Gc<crate::System::ComponentModel::CollectionChangeEventHandler>);
            inst fn add_ColumnPropertyChanged(value: __il::Gc<crate::System::ComponentModel::CollectionChangeEventHandler>);
            inst fn get_ColumnsImplementingIChangeTracking() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::DataColumn>>>;
            inst fn get_ColumnsImplementingIChangeTrackingCount() -> i32;
            inst fn get_ColumnsImplementingIRevertibleChangeTrackingCount() -> i32;
            inst fn get_Item_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Data::DataColumn> = "get_Item";
            inst fn get_Item_Il2CppString_Il2CppString2(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Data::DataColumn> = "get_Item";
            inst fn get_Item_i32_0(index: i32) -> __il::Gc<crate::System::Data::DataColumn> = "get_Item";
            virtual(12) fn get_List() -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn remove_CollectionChanged(value: __il::Gc<crate::System::ComponentModel::CollectionChangeEventHandler>);
            inst fn remove_ColumnPropertyChanged(value: __il::Gc<crate::System::ComponentModel::CollectionChangeEventHandler>);
        }
    }
}
