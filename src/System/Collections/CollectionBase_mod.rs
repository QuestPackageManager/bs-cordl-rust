use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+CollectionBase")]
cordl_type! {
    #[il2cpp("System.Collections", "CollectionBase", feature = "System+Collections+CollectionBase")]
    class CollectionBase: __il::Il2CppObject, contract = CollectionBase_Methods {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IList,
        }
        fields {
            pub _list: __il::Gc<crate::System::Collections::ArrayList>,
        }
        methods {
            inst fn Clear();
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New();
            virtual(22) fn OnClear();
            virtual(27) fn OnClearComplete();
            virtual(21) fn OnInsert(index: i32, value: __il::Gc<__il::Il2CppObject>);
            virtual(26) fn OnInsertComplete(index: i32, value: __il::Gc<__il::Il2CppObject>);
            virtual(23) fn OnRemove(index: i32, value: __il::Gc<__il::Il2CppObject>);
            virtual(28) fn OnRemoveComplete(index: i32, value: __il::Gc<__il::Il2CppObject>);
            virtual(20) fn OnSet(index: i32, oldValue: __il::Gc<__il::Il2CppObject>, newValue: __il::Gc<__il::Il2CppObject>);
            virtual(25) fn OnSetComplete(index: i32, oldValue: __il::Gc<__il::Il2CppObject>, newValue: __il::Gc<__il::Il2CppObject>);
            virtual(24) fn OnValidate(value: __il::Gc<__il::Il2CppObject>);
            inst fn RemoveAt(index: i32);
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IList_Add(value: __il::Gc<__il::Il2CppObject>) -> i32 = "System.Collections.IList.Add";
            inst fn System_Collections_IList_Contains(value: __il::Gc<__il::Il2CppObject>) -> bool = "System.Collections.IList.Contains";
            inst fn System_Collections_IList_IndexOf(value: __il::Gc<__il::Il2CppObject>) -> i32 = "System.Collections.IList.IndexOf";
            inst fn System_Collections_IList_Insert(index: i32, value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IList.Insert";
            inst fn System_Collections_IList_Remove(value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IList.Remove";
            inst fn System_Collections_IList_get_IsFixedSize() -> bool = "System.Collections.IList.get_IsFixedSize";
            inst fn System_Collections_IList_get_IsReadOnly() -> bool = "System.Collections.IList.get_IsReadOnly";
            inst fn System_Collections_IList_get_Item(index: i32) -> __il::Gc<__il::Il2CppObject> = "System.Collections.IList.get_Item";
            inst fn System_Collections_IList_set_Item(index: i32, value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IList.set_Item";
            inst fn _ctor() = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_InnerList() -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn get_List() -> __il::Gc<crate::System::Collections::IList>;
        }
    }
}
