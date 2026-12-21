use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+ObjectModel+Collection_1")]
cordl_type! {
    #[il2cpp("System.Collections.ObjectModel", "Collection`1", feature = "System+Collections+ObjectModel+Collection_1")]
    class Collection_1<T>: __il::Il2CppObject {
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
            pub items: __il::Gc<crate::System::Collections::Generic::IList_1<T>>,
        }
        methods {
            inst fn Add(item: T);
            inst fn Clear();
            virtual(35) fn ClearItems();
            inst fn Contains(item: T) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<T>>, index: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>>;
            inst fn IndexOf(item: T) -> i32;
            inst fn Insert(index: i32, item: T);
            virtual(36) fn InsertItem(index: i32, item: T);
            static fn IsCompatibleObject(value: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New_0();
            ctor fn New_IList_1_1(list: __il::Gc<crate::System::Collections::Generic::IList_1<T>>);
            inst fn Remove(item: T) -> bool;
            inst fn RemoveAt(index: i32);
            virtual(37) fn RemoveItem(index: i32);
            virtual(38) fn SetItem(index: i32, item: T);
            inst fn System_Collections_Generic_ICollection_T__get_IsReadOnly() -> bool = "System.Collections.Generic.ICollection<T>.get_IsReadOnly";
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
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
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IList_1_1(list: __il::Gc<crate::System::Collections::Generic::IList_1<T>>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(index: i32) -> T;
            inst fn get_Items() -> __il::Gc<crate::System::Collections::Generic::IList_1<T>>;
            inst fn set_Item(index: i32, value: T);
        }
    }
}
