use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Specialized+StringCollection")]
cordl_type! {
    #[il2cpp("System.Collections.Specialized", "StringCollection", feature = "System+Collections+Specialized+StringCollection")]
    class StringCollection: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IList,
        }
        fields {
            pub data: __il::Gc<crate::System::Collections::ArrayList>,
        }
        methods {
            inst fn Add(value: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn Clear();
            inst fn Contains(value: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, index: i32);
            inst fn IndexOf(value: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn Insert(index: i32, value: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn Remove(value: __il::Gc<__il::Il2CppString>);
            inst fn RemoveAt(index: i32);
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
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
            inst fn get_IsSynchronized() -> bool;
            inst fn get_Item(index: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
            inst fn set_Item(index: i32, value: __il::Gc<__il::Il2CppString>);
        }
    }
}
