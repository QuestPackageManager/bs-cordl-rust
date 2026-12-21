use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+List_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "List`1", feature = "System+Collections+Generic+List_1")]
    class List_1<T>: __il::Il2CppObject {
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
            pub _items: __il::Gc<__il::Il2CppArray<T>>,
            pub _size: i32,
            pub _version: i32,
            pub _syncRoot: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "System+Collections+Generic+List_1+Enumerator")]
            pub Enumerator = crate::System::Collections::Generic::List_1_Enumerator<T>;
        }
        methods {
            inst fn Add(item: T);
            inst fn AddEnumerable(enumerable: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            inst fn AddRange(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            inst fn AddWithResize(item: T);
            inst fn AsReadOnly() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<T>>;
            inst fn BinarySearch_T1(item: T) -> i32 = "BinarySearch";
            inst fn BinarySearch_T_IComparer_1_2(item: T, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<T>>) -> i32 = "BinarySearch";
            inst fn BinarySearch_i32_i32_T_IComparer_1_0(index: i32, count: i32, item: T, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<T>>) -> i32 = "BinarySearch";
            inst fn Clear();
            inst fn Contains(item: T) -> bool;
            inst fn ConvertAll<TOutput>(converter: __il::Gc<crate::System::Converter_2<T, TOutput>>) -> __il::Gc<crate::System::Collections::Generic::List_1<TOutput>>;
            inst fn CopyTo_Il2CppArray0(array: __il::Gc<__il::Il2CppArray<T>>) = "CopyTo";
            inst fn CopyTo_Il2CppArray_i32_2(array: __il::Gc<__il::Il2CppArray<T>>, arrayIndex: i32) = "CopyTo";
            inst fn CopyTo_i32_Il2CppArray_i32_i32_1(index: i32, array: __il::Gc<__il::Il2CppArray<T>>, arrayIndex: i32, count: i32) = "CopyTo";
            inst fn EnsureCapacity(min: i32);
            inst fn Exists(_cordl_match: __il::Gc<crate::System::Predicate_1<T>>) -> bool;
            inst fn Find(_cordl_match: __il::Gc<crate::System::Predicate_1<T>>) -> T;
            inst fn FindAll(_cordl_match: __il::Gc<crate::System::Predicate_1<T>>) -> __il::Gc<crate::System::Collections::Generic::List_1<T>>;
            inst fn FindIndex_Predicate_1_0(_cordl_match: __il::Gc<crate::System::Predicate_1<T>>) -> i32 = "FindIndex";
            inst fn FindIndex_i32_Predicate_1_1(startIndex: i32, _cordl_match: __il::Gc<crate::System::Predicate_1<T>>) -> i32 = "FindIndex";
            inst fn FindIndex_i32_i32_Predicate_1_2(startIndex: i32, count: i32, _cordl_match: __il::Gc<crate::System::Predicate_1<T>>) -> i32 = "FindIndex";
            inst fn FindLast(_cordl_match: __il::Gc<crate::System::Predicate_1<T>>) -> T;
            inst fn ForEach(action: __il::Gc<crate::System::Action_1<T>>);
            inst fn GetEnumerator() -> crate::System::Collections::Generic::List_1_Enumerator<T>;
            inst fn GetRange(index: i32, count: i32) -> __il::Gc<crate::System::Collections::Generic::List_1<T>>;
            inst fn IndexOf(item: T) -> i32;
            inst fn Insert(index: i32, item: T);
            inst fn InsertRange(index: i32, collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            static fn IsCompatibleObject(value: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New_0();
            ctor fn New_IEnumerable_1_2(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            ctor fn New_i32_1(capacity: i32);
            inst fn Remove(item: T) -> bool;
            inst fn RemoveAll(_cordl_match: __il::Gc<crate::System::Predicate_1<T>>) -> i32;
            inst fn RemoveAt(index: i32);
            inst fn RemoveRange(index: i32, count: i32);
            inst fn Reverse_0() = "Reverse";
            inst fn Reverse_i32_i32_1(index: i32, count: i32) = "Reverse";
            inst fn Sort_0() = "Sort";
            inst fn Sort_Comparison_1_3(comparison: __il::Gc<crate::System::Comparison_1<T>>) = "Sort";
            inst fn Sort_IComparer_1_1(comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<T>>) = "Sort";
            inst fn Sort_i32_i32_IComparer_1_2(index: i32, count: i32, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<T>>) = "Sort";
            inst fn System_Collections_Generic_ICollection_T__get_IsReadOnly() -> bool = "System.Collections.Generic.ICollection<T>.get_IsReadOnly";
            inst fn System_Collections_Generic_IEnumerable_T__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>> = "System.Collections.Generic.IEnumerable<T>.GetEnumerator";
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, arrayIndex: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn System_Collections_IList_Add(item: __il::Gc<__il::Il2CppObject>) -> i32 = "System.Collections.IList.Add";
            inst fn System_Collections_IList_Contains(item: __il::Gc<__il::Il2CppObject>) -> bool = "System.Collections.IList.Contains";
            inst fn System_Collections_IList_IndexOf(item: __il::Gc<__il::Il2CppObject>) -> i32 = "System.Collections.IList.IndexOf";
            inst fn System_Collections_IList_Insert(index: i32, item: __il::Gc<__il::Il2CppObject>) = "System.Collections.IList.Insert";
            inst fn System_Collections_IList_Remove(item: __il::Gc<__il::Il2CppObject>) = "System.Collections.IList.Remove";
            inst fn System_Collections_IList_get_IsFixedSize() -> bool = "System.Collections.IList.get_IsFixedSize";
            inst fn System_Collections_IList_get_IsReadOnly() -> bool = "System.Collections.IList.get_IsReadOnly";
            inst fn System_Collections_IList_get_Item(index: i32) -> __il::Gc<__il::Il2CppObject> = "System.Collections.IList.get_Item";
            inst fn System_Collections_IList_set_Item(index: i32, value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IList.set_Item";
            inst fn ToArray() -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn TrimExcess();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IEnumerable_1_2(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) = ".ctor";
            inst fn _ctor_i32_1(capacity: i32) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_Count() -> i32;
            inst fn get_Item(index: i32) -> T;
            inst fn set_Capacity(value: i32);
            inst fn set_Item(index: i32, value: T);
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+List_1+Enumerator")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "List`1/Enumerator", feature = "System+Collections+Generic+List_1+Enumerator")]
    struct List_1_Enumerator<T> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<T>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _list: __il::Gc<crate::System::Collections::Generic::List_1<T>>,
            pub _index: i32,
            pub _version: i32,
            pub _current: T,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn MoveNextRare() -> bool;
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>) = ".ctor";
            inst fn get_Current() -> T;
        }
    }
}
