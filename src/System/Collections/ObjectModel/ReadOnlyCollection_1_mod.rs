use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+ObjectModel+ReadOnlyCollection_1")]
cordl_type! {
    #[il2cpp("System.Collections.ObjectModel", "ReadOnlyCollection`1", feature = "System+Collections+ObjectModel+ReadOnlyCollection_1")]
    class ReadOnlyCollection_1<T>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<T>,
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::Generic::IList_1<T>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<T>,
            crate::System::Collections::Generic::IReadOnlyList_1<T>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IList,
        }
        fields {
            pub list: __il::Gc<crate::System::Collections::Generic::IList_1<T>>,
            pub _syncRoot: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Contains(value: T) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<T>>, index: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>>;
            inst fn IndexOf(value: T) -> i32;
            static fn IsCompatibleObject(value: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New(list: __il::Gc<crate::System::Collections::Generic::IList_1<T>>);
            inst fn System_Collections_Generic_ICollection_T__Add(value: T) = "System.Collections.Generic.ICollection<T>.Add";
            inst fn System_Collections_Generic_ICollection_T__Clear() = "System.Collections.Generic.ICollection<T>.Clear";
            inst fn System_Collections_Generic_ICollection_T__Remove(value: T) -> bool = "System.Collections.Generic.ICollection<T>.Remove";
            inst fn System_Collections_Generic_ICollection_T__get_IsReadOnly() -> bool = "System.Collections.Generic.ICollection<T>.get_IsReadOnly";
            inst fn System_Collections_Generic_IList_T__Insert(index: i32, value: T) = "System.Collections.Generic.IList<T>.Insert";
            inst fn System_Collections_Generic_IList_T__RemoveAt(index: i32) = "System.Collections.Generic.IList<T>.RemoveAt";
            inst fn System_Collections_Generic_IList_T__get_Item(index: i32) -> T = "System.Collections.Generic.IList<T>.get_Item";
            inst fn System_Collections_Generic_IList_T__set_Item(index: i32, value: T) = "System.Collections.Generic.IList<T>.set_Item";
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn System_Collections_IList_Add(value: __il::Gc<__il::Il2CppObject>) -> i32 = "System.Collections.IList.Add";
            inst fn System_Collections_IList_Clear() = "System.Collections.IList.Clear";
            inst fn System_Collections_IList_Contains(value: __il::Gc<__il::Il2CppObject>) -> bool = "System.Collections.IList.Contains";
            inst fn System_Collections_IList_IndexOf(value: __il::Gc<__il::Il2CppObject>) -> i32 = "System.Collections.IList.IndexOf";
            inst fn System_Collections_IList_Insert(index: i32, value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IList.Insert";
            inst fn System_Collections_IList_Remove(value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IList.Remove";
            inst fn System_Collections_IList_RemoveAt(index: i32) = "System.Collections.IList.RemoveAt";
            inst fn System_Collections_IList_get_IsFixedSize() -> bool = "System.Collections.IList.get_IsFixedSize";
            inst fn System_Collections_IList_get_IsReadOnly() -> bool = "System.Collections.IList.get_IsReadOnly";
            inst fn System_Collections_IList_get_Item(index: i32) -> __il::Gc<__il::Il2CppObject> = "System.Collections.IList.get_Item";
            inst fn System_Collections_IList_set_Item(index: i32, value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IList.set_Item";
            inst fn _ctor(list: __il::Gc<crate::System::Collections::Generic::IList_1<T>>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(index: i32) -> T;
        }
    }
}
