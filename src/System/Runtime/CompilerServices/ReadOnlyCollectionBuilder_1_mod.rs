use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+ReadOnlyCollectionBuilder_1")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "ReadOnlyCollectionBuilder`1", feature = "System+Runtime+CompilerServices+ReadOnlyCollectionBuilder_1")]
    class ReadOnlyCollectionBuilder_1<T>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<T>,
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::Generic::IList_1<T>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IList,
        }
        fields {
            pub _items: __il::Gc<__il::Il2CppArray<T>>,
            pub _size: i32,
            pub _version: i32,
        }
        types {
            #[cfg(feature = "System+Runtime+CompilerServices+ReadOnlyCollectionBuilder_1+Enumerator")]
            pub Enumerator = crate::System::Runtime::CompilerServices::ReadOnlyCollectionBuilder_1_Enumerator<T>;
        }
        methods {
            inst fn Add(item: T);
            inst fn Clear();
            inst fn Contains(item: T) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<T>>, arrayIndex: i32);
            inst fn EnsureCapacity(min: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>>;
            inst fn IndexOf(item: T) -> i32;
            inst fn Insert(index: i32, item: T);
            static fn IsCompatibleObject(value: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New_0();
            ctor fn New_i32_1(capacity: i32);
            inst fn Remove(item: T) -> bool;
            inst fn RemoveAt(index: i32);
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
            inst fn ToArray() -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn ToReadOnlyCollection() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<T>>;
            static fn ValidateNullValue(value: __il::Gc<__il::Il2CppObject>, argument: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(capacity: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(index: i32) -> T;
            inst fn set_Capacity(value: i32);
            inst fn set_Item(index: i32, value: T);
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+CompilerServices+ReadOnlyCollectionBuilder_1+Enumerator"
)]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "ReadOnlyCollectionBuilder`1/Enumerator", feature = "System+Runtime+CompilerServices+ReadOnlyCollectionBuilder_1+Enumerator")]
    class ReadOnlyCollectionBuilder_1_Enumerator<T>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<T>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _builder: __il::Gc<crate::System::Runtime::CompilerServices::ReadOnlyCollectionBuilder_1<T>>,
            pub _version: i32,
            pub _index: i32,
            pub _current: T,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            ctor fn New(builder: __il::Gc<crate::System::Runtime::CompilerServices::ReadOnlyCollectionBuilder_1<T>>);
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(builder: __il::Gc<crate::System::Runtime::CompilerServices::ReadOnlyCollectionBuilder_1<T>>) = ".ctor";
            inst fn get_Current() -> T;
        }
    }
}
