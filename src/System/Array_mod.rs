use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Array")]
cordl_type! {
    #[il2cpp("System", "Array", feature = "System+Array")]
    class Array: __il::Il2CppObject, contract = Array_Methods {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IList,
            crate::System::Collections::IStructuralComparable,
            crate::System::Collections::IStructuralEquatable,
            crate::System::ICloneable,
        }
        types {
            #[cfg(feature = "System+Array+ArrayEnumerator")]
            pub ArrayEnumerator = crate::System::Array_ArrayEnumerator;
            #[cfg(feature = "System+Array+EmptyInternalEnumerator_1")]
            pub EmptyInternalEnumerator_1<T> = crate::System::Array_EmptyInternalEnumerator_1<T>;
            #[cfg(feature = "System+Array+InternalEnumerator_1")]
            pub InternalEnumerator_1<T> = crate::System::Array_InternalEnumerator_1<T>;
            #[cfg(feature = "System+Array+RawData")]
            pub RawData = crate::System::Array_RawData;
            #[cfg(feature = "System+Array+SorterGenericArray")]
            pub SorterGenericArray = crate::System::Array_SorterGenericArray;
            #[cfg(feature = "System+Array+SorterObjectArray")]
            pub SorterObjectArray = crate::System::Array_SorterObjectArray;
        }
        methods {
            static fn AsReadOnly<T>(array: __il::Gc<__il::Il2CppArray<T>>) -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<T>>;
            static fn BinarySearch_Array_Il2CppObject0(array: __il::Gc<crate::System::Array>, value: __il::Gc<__il::Il2CppObject>) -> i32 = "BinarySearch";
            static fn BinarySearch_Array_Il2CppObject_IComparer2(array: __il::Gc<crate::System::Array>, value: __il::Gc<__il::Il2CppObject>, comparer: __il::Gc<crate::System::Collections::IComparer>) -> i32 = "BinarySearch";
            static fn BinarySearch_Array_i32_i32_Il2CppObject1(array: __il::Gc<crate::System::Array>, index: i32, length: i32, value: __il::Gc<__il::Il2CppObject>) -> i32 = "BinarySearch";
            static fn BinarySearch_Array_i32_i32_Il2CppObject_IComparer3(array: __il::Gc<crate::System::Array>, index: i32, length: i32, value: __il::Gc<__il::Il2CppObject>, comparer: __il::Gc<crate::System::Collections::IComparer>) -> i32 = "BinarySearch";
            static fn BinarySearch_Il2CppArray_T4<T>(array: __il::Gc<__il::Il2CppArray<T>>, value: T) -> i32 = "BinarySearch";
            static fn BinarySearch_Il2CppArray_T_IComparer_1_5<T>(array: __il::Gc<__il::Il2CppArray<T>>, value: T, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<T>>) -> i32 = "BinarySearch";
            static fn BinarySearch_Il2CppArray_i32_i32_T6<T>(array: __il::Gc<__il::Il2CppArray<T>>, index: i32, length: i32, value: T) -> i32 = "BinarySearch";
            static fn BinarySearch_Il2CppArray_i32_i32_T_IComparer_1_7<T>(array: __il::Gc<__il::Il2CppArray<T>>, index: i32, length: i32, value: T, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<T>>) -> i32 = "BinarySearch";
            static fn CanAssignArrayElement(source: __il::Gc<crate::System::Type>, target: __il::Gc<crate::System::Type>) -> bool;
            static fn Clear(array: __il::Gc<crate::System::Array>, index: i32, length: i32);
            static fn ClearInternal(a: __il::Gc<crate::System::Array>, index: i32, count: i32);
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            static fn CombineHashCodes(h1: i32, h2: i32) -> i32;
            static fn ConstrainedCopy(sourceArray: __il::Gc<crate::System::Array>, sourceIndex: i32, destinationArray: __il::Gc<crate::System::Array>, destinationIndex: i32, length: i32);
            static fn ConvertAll<TInput, TOutput>(array: __il::Gc<__il::Il2CppArray<TInput>>, converter: __il::Gc<crate::System::Converter_2<TInput, TOutput>>) -> __il::Gc<__il::Il2CppArray<TOutput>>;
            inst fn CopyTo_i32_0(array: __il::Gc<crate::System::Array>, index: i32) = "CopyTo";
            inst fn CopyTo_i64_1(array: __il::Gc<crate::System::Array>, index: i64) = "CopyTo";
            static fn Copy_Array_i32_2(sourceArray: __il::Gc<crate::System::Array>, destinationArray: __il::Gc<crate::System::Array>, length: i32) = "Copy";
            static fn Copy_Array_i64_0(sourceArray: __il::Gc<crate::System::Array>, destinationArray: __il::Gc<crate::System::Array>, length: i64) = "Copy";
            static fn Copy_i32_Array_i32_i32_3(sourceArray: __il::Gc<crate::System::Array>, sourceIndex: i32, destinationArray: __il::Gc<crate::System::Array>, destinationIndex: i32, length: i32) = "Copy";
            static fn Copy_i64_Array_i64_i64_1(sourceArray: __il::Gc<crate::System::Array>, sourceIndex: i64, destinationArray: __il::Gc<crate::System::Array>, destinationIndex: i64, length: i64) = "Copy";
            static fn CreateArrayTypeMismatchException() -> __il::Gc<crate::System::ArrayTypeMismatchException>;
            static fn CreateInstanceImpl(elementType: __il::Gc<crate::System::Type>, lengths: __il::Gc<__il::Il2CppArray<i32>>, bounds: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<crate::System::Array>;
            static fn CreateInstance_Il2CppArray0(elementType: __il::Gc<crate::System::Type>, lengths: __il::Gc<__il::Il2CppArray<i64>>) -> __il::Gc<crate::System::Array> = "CreateInstance";
            static fn CreateInstance_Il2CppArray4(elementType: __il::Gc<crate::System::Type>, lengths: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<crate::System::Array> = "CreateInstance";
            static fn CreateInstance_Il2CppArray_Il2CppArray5(elementType: __il::Gc<crate::System::Type>, lengths: __il::Gc<__il::Il2CppArray<i32>>, lowerBounds: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<crate::System::Array> = "CreateInstance";
            static fn CreateInstance_i32_1(elementType: __il::Gc<crate::System::Type>, length: i32) -> __il::Gc<crate::System::Array> = "CreateInstance";
            static fn CreateInstance_i32_i32_2(elementType: __il::Gc<crate::System::Type>, length1: i32, length2: i32) -> __il::Gc<crate::System::Array> = "CreateInstance";
            static fn CreateInstance_i32_i32_i32_3(elementType: __il::Gc<crate::System::Type>, length1: i32, length2: i32, length3: i32) -> __il::Gc<crate::System::Array> = "CreateInstance";
            static fn Empty<T>() -> __il::Gc<__il::Il2CppArray<T>>;
            static fn Exists<T>(array: __il::Gc<__il::Il2CppArray<T>>, _cordl_match: __il::Gc<crate::System::Predicate_1<T>>) -> bool;
            static fn FastCopy(source: __il::Gc<crate::System::Array>, source_idx: i32, dest: __il::Gc<crate::System::Array>, dest_idx: i32, length: i32) -> bool;
            static fn Fill_Il2CppArray_T0<T>(array: __il::Gc<__il::Il2CppArray<T>>, value: T) = "Fill";
            static fn Fill_i32_i32_1<T>(array: __il::Gc<__il::Il2CppArray<T>>, value: T, startIndex: i32, count: i32) = "Fill";
            static fn Find<T>(array: __il::Gc<__il::Il2CppArray<T>>, _cordl_match: __il::Gc<crate::System::Predicate_1<T>>) -> T;
            static fn FindAll<T>(array: __il::Gc<__il::Il2CppArray<T>>, _cordl_match: __il::Gc<crate::System::Predicate_1<T>>) -> __il::Gc<__il::Il2CppArray<T>>;
            static fn FindIndex_Predicate_1_0<T>(array: __il::Gc<__il::Il2CppArray<T>>, _cordl_match: __il::Gc<crate::System::Predicate_1<T>>) -> i32 = "FindIndex";
            static fn FindIndex_i32_Predicate_1_1<T>(array: __il::Gc<__il::Il2CppArray<T>>, startIndex: i32, _cordl_match: __il::Gc<crate::System::Predicate_1<T>>) -> i32 = "FindIndex";
            static fn FindIndex_i32_i32_Predicate_1_2<T>(array: __il::Gc<__il::Il2CppArray<T>>, startIndex: i32, count: i32, _cordl_match: __il::Gc<crate::System::Predicate_1<T>>) -> i32 = "FindIndex";
            static fn FindLast<T>(array: __il::Gc<__il::Il2CppArray<T>>, _cordl_match: __il::Gc<crate::System::Predicate_1<T>>) -> T;
            static fn FindLastIndex_Predicate_1_0<T>(array: __il::Gc<__il::Il2CppArray<T>>, _cordl_match: __il::Gc<crate::System::Predicate_1<T>>) -> i32 = "FindLastIndex";
            static fn FindLastIndex_i32_Predicate_1_1<T>(array: __il::Gc<__il::Il2CppArray<T>>, startIndex: i32, _cordl_match: __il::Gc<crate::System::Predicate_1<T>>) -> i32 = "FindLastIndex";
            static fn FindLastIndex_i32_i32_Predicate_1_2<T>(array: __il::Gc<__il::Il2CppArray<T>>, startIndex: i32, count: i32, _cordl_match: __il::Gc<crate::System::Predicate_1<T>>) -> i32 = "FindLastIndex";
            static fn ForEach<T>(array: __il::Gc<__il::Il2CppArray<T>>, action: __il::Gc<crate::System::Action_1<T>>);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn GetGenericValueImpl<T>(pos: i32, value: __il::ByRefMut<T>);
            inst fn GetLength(dimension: i32) -> i32;
            inst fn GetLongLength(dimension: i32) -> i64;
            inst fn GetLowerBound(dimension: i32) -> i32;
            static fn GetMedian(low: i32, hi: i32) -> i32;
            inst fn GetRank() -> i32;
            inst fn GetRawSzArrayData() -> u8 as __il::ByRefMut<u8>;
            inst fn GetUpperBound(dimension: i32) -> i32;
            inst fn GetValueImpl(pos: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetValue_Il2CppArray3(indices: __il::Gc<__il::Il2CppArray<i64>>) -> __il::Gc<__il::Il2CppObject> = "GetValue";
            inst fn GetValue_Il2CppArray4(indices: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppObject> = "GetValue";
            inst fn GetValue_i32_5(index: i32) -> __il::Gc<__il::Il2CppObject> = "GetValue";
            inst fn GetValue_i32_i32_6(index1: i32, index2: i32) -> __il::Gc<__il::Il2CppObject> = "GetValue";
            inst fn GetValue_i32_i32_i32_7(index1: i32, index2: i32, index3: i32) -> __il::Gc<__il::Il2CppObject> = "GetValue";
            inst fn GetValue_i64_0(index: i64) -> __il::Gc<__il::Il2CppObject> = "GetValue";
            inst fn GetValue_i64_i64_1(index1: i64, index2: i64) -> __il::Gc<__il::Il2CppObject> = "GetValue";
            inst fn GetValue_i64_i64_i64_2(index1: i64, index2: i64, index3: i64) -> __il::Gc<__il::Il2CppObject> = "GetValue";
            static fn IndexOfImpl<T>(array: __il::Gc<__il::Il2CppArray<T>>, value: T, startIndex: i32, count: i32) -> i32;
            static fn IndexOf_Array_Il2CppObject0(array: __il::Gc<crate::System::Array>, value: __il::Gc<__il::Il2CppObject>) -> i32 = "IndexOf";
            static fn IndexOf_Array_Il2CppObject_i32_1(array: __il::Gc<crate::System::Array>, value: __il::Gc<__il::Il2CppObject>, startIndex: i32) -> i32 = "IndexOf";
            static fn IndexOf_Array_Il2CppObject_i32_i32_2(array: __il::Gc<crate::System::Array>, value: __il::Gc<__il::Il2CppObject>, startIndex: i32, count: i32) -> i32 = "IndexOf";
            static fn IndexOf_Il2CppArray_T3<T>(array: __il::Gc<__il::Il2CppArray<T>>, value: T) -> i32 = "IndexOf";
            static fn IndexOf_Il2CppArray_T_i32_4<T>(array: __il::Gc<__il::Il2CppArray<T>>, value: T, startIndex: i32) -> i32 = "IndexOf";
            static fn IndexOf_Il2CppArray_T_i32_i32_5<T>(array: __il::Gc<__il::Il2CppArray<T>>, value: T, startIndex: i32, count: i32) -> i32 = "IndexOf";
            inst fn Initialize();
            inst fn InternalArray__ICollection_Add<T>(item: T);
            inst fn InternalArray__ICollection_Clear();
            inst fn InternalArray__ICollection_Contains<T>(item: T) -> bool;
            inst fn InternalArray__ICollection_CopyTo<T>(array: __il::Gc<__il::Il2CppArray<T>>, arrayIndex: i32);
            inst fn InternalArray__ICollection_Remove<T>(item: T) -> bool;
            inst fn InternalArray__ICollection_get_Count() -> i32;
            inst fn InternalArray__ICollection_get_IsReadOnly() -> bool;
            inst fn InternalArray__IEnumerable_GetEnumerator<T>() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>>;
            inst fn InternalArray__IReadOnlyCollection_get_Count() -> i32;
            inst fn InternalArray__IReadOnlyList_get_Item<T>(index: i32) -> T;
            inst fn InternalArray__IndexOf<T>(item: T) -> i32;
            inst fn InternalArray__Insert<T>(index: i32, item: T);
            inst fn InternalArray__RemoveAt(index: i32);
            inst fn InternalArray__get_Item<T>(index: i32) -> T;
            inst fn InternalArray__set_Item<T>(index: i32, item: T);
            static fn LastIndexOfImpl<T>(array: __il::Gc<__il::Il2CppArray<T>>, value: T, startIndex: i32, count: i32) -> i32;
            static fn LastIndexOf_Array_Il2CppObject0(array: __il::Gc<crate::System::Array>, value: __il::Gc<__il::Il2CppObject>) -> i32 = "LastIndexOf";
            static fn LastIndexOf_Array_Il2CppObject_i32_1(array: __il::Gc<crate::System::Array>, value: __il::Gc<__il::Il2CppObject>, startIndex: i32) -> i32 = "LastIndexOf";
            static fn LastIndexOf_Array_Il2CppObject_i32_i32_2(array: __il::Gc<crate::System::Array>, value: __il::Gc<__il::Il2CppObject>, startIndex: i32, count: i32) -> i32 = "LastIndexOf";
            static fn LastIndexOf_Il2CppArray_T3<T>(array: __il::Gc<__il::Il2CppArray<T>>, value: T) -> i32 = "LastIndexOf";
            static fn LastIndexOf_Il2CppArray_T_i32_4<T>(array: __il::Gc<__il::Il2CppArray<T>>, value: T, startIndex: i32) -> i32 = "LastIndexOf";
            static fn LastIndexOf_Il2CppArray_T_i32_i32_5<T>(array: __il::Gc<__il::Il2CppArray<T>>, value: T, startIndex: i32, count: i32) -> i32 = "LastIndexOf";
            ctor fn New();
            static fn Resize<T>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<T>>>, newSize: i32);
            static fn Reverse_Array0(array: __il::Gc<crate::System::Array>) = "Reverse";
            static fn Reverse_Array_i32_i32_1(array: __il::Gc<crate::System::Array>, index: i32, length: i32) = "Reverse";
            static fn Reverse_Il2CppArray2<T>(array: __il::Gc<__il::Il2CppArray<T>>) = "Reverse";
            static fn Reverse_Il2CppArray_i32_i32_3<T>(array: __il::Gc<__il::Il2CppArray<T>>, index: i32, length: i32) = "Reverse";
            inst fn SetGenericValueImpl<T>(pos: i32, value: __il::ByRefMut<T>);
            inst fn SetValueImpl(value: __il::Gc<__il::Il2CppObject>, pos: i32);
            inst fn SetValue_Il2CppArray3(value: __il::Gc<__il::Il2CppObject>, indices: __il::Gc<__il::Il2CppArray<i64>>) = "SetValue";
            inst fn SetValue_Il2CppArray4(value: __il::Gc<__il::Il2CppObject>, indices: __il::Gc<__il::Il2CppArray<i32>>) = "SetValue";
            inst fn SetValue_i32_5(value: __il::Gc<__il::Il2CppObject>, index: i32) = "SetValue";
            inst fn SetValue_i32_i32_6(value: __il::Gc<__il::Il2CppObject>, index1: i32, index2: i32) = "SetValue";
            inst fn SetValue_i32_i32_i32_7(value: __il::Gc<__il::Il2CppObject>, index1: i32, index2: i32, index3: i32) = "SetValue";
            inst fn SetValue_i64_0(value: __il::Gc<__il::Il2CppObject>, index: i64) = "SetValue";
            inst fn SetValue_i64_i64_1(value: __il::Gc<__il::Il2CppObject>, index1: i64, index2: i64) = "SetValue";
            inst fn SetValue_i64_i64_i64_2(value: __il::Gc<__il::Il2CppObject>, index1: i64, index2: i64, index3: i64) = "SetValue";
            static fn SortImpl(keys: __il::Gc<crate::System::Array>, items: __il::Gc<crate::System::Array>, index: i32, length: i32, comparer: __il::Gc<crate::System::Collections::IComparer>);
            static fn Sort_Array0(array: __il::Gc<crate::System::Array>) = "Sort";
            static fn Sort_Array_Array4(keys: __il::Gc<crate::System::Array>, items: __il::Gc<crate::System::Array>) = "Sort";
            static fn Sort_Array_Array_IComparer5(keys: __il::Gc<crate::System::Array>, items: __il::Gc<crate::System::Array>, comparer: __il::Gc<crate::System::Collections::IComparer>) = "Sort";
            static fn Sort_Array_Array_i32_i32_6(keys: __il::Gc<crate::System::Array>, items: __il::Gc<crate::System::Array>, index: i32, length: i32) = "Sort";
            static fn Sort_Array_Array_i32_i32_IComparer7(keys: __il::Gc<crate::System::Array>, items: __il::Gc<crate::System::Array>, index: i32, length: i32, comparer: __il::Gc<crate::System::Collections::IComparer>) = "Sort";
            static fn Sort_Array_IComparer2(array: __il::Gc<crate::System::Array>, comparer: __il::Gc<crate::System::Collections::IComparer>) = "Sort";
            static fn Sort_Array_i32_i32_1(array: __il::Gc<crate::System::Array>, index: i32, length: i32) = "Sort";
            static fn Sort_Array_i32_i32_IComparer3(array: __il::Gc<crate::System::Array>, index: i32, length: i32, comparer: __il::Gc<crate::System::Collections::IComparer>) = "Sort";
            static fn Sort_Il2CppArray8<T>(array: __il::Gc<__il::Il2CppArray<T>>) = "Sort";
            static fn Sort_Il2CppArray_Comparison_1_12<T>(array: __il::Gc<__il::Il2CppArray<T>>, comparison: __il::Gc<crate::System::Comparison_1<T>>) = "Sort";
            static fn Sort_Il2CppArray_IComparer_1_10<T>(array: __il::Gc<__il::Il2CppArray<T>>, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<T>>) = "Sort";
            static fn Sort_Il2CppArray_Il2CppArray13<TKey, TValue>(keys: __il::Gc<__il::Il2CppArray<TKey>>, items: __il::Gc<__il::Il2CppArray<TValue>>) = "Sort";
            static fn Sort_Il2CppArray_Il2CppArray_IComparer_1_15<TKey, TValue>(keys: __il::Gc<__il::Il2CppArray<TKey>>, items: __il::Gc<__il::Il2CppArray<TValue>>, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>) = "Sort";
            static fn Sort_Il2CppArray_Il2CppArray_i32_i32_14<TKey, TValue>(keys: __il::Gc<__il::Il2CppArray<TKey>>, items: __il::Gc<__il::Il2CppArray<TValue>>, index: i32, length: i32) = "Sort";
            static fn Sort_Il2CppArray_Il2CppArray_i32_i32_IComparer_1_16<TKey, TValue>(keys: __il::Gc<__il::Il2CppArray<TKey>>, items: __il::Gc<__il::Il2CppArray<TValue>>, index: i32, length: i32, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>) = "Sort";
            static fn Sort_Il2CppArray_i32_i32_9<T>(array: __il::Gc<__il::Il2CppArray<T>>, index: i32, length: i32) = "Sort";
            static fn Sort_Il2CppArray_i32_i32_IComparer_1_11<T>(array: __il::Gc<__il::Il2CppArray<T>>, index: i32, length: i32, comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<T>>) = "Sort";
            inst fn System_Collections_ICollection_get_Count() -> i32 = "System.Collections.ICollection.get_Count";
            inst fn System_Collections_IList_Add(value: __il::Gc<__il::Il2CppObject>) -> i32 = "System.Collections.IList.Add";
            inst fn System_Collections_IList_Clear() = "System.Collections.IList.Clear";
            inst fn System_Collections_IList_Contains(value: __il::Gc<__il::Il2CppObject>) -> bool = "System.Collections.IList.Contains";
            inst fn System_Collections_IList_IndexOf(value: __il::Gc<__il::Il2CppObject>) -> i32 = "System.Collections.IList.IndexOf";
            inst fn System_Collections_IList_Insert(index: i32, value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IList.Insert";
            inst fn System_Collections_IList_Remove(value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IList.Remove";
            inst fn System_Collections_IList_RemoveAt(index: i32) = "System.Collections.IList.RemoveAt";
            inst fn System_Collections_IList_get_IsReadOnly() -> bool = "System.Collections.IList.get_IsReadOnly";
            inst fn System_Collections_IList_get_Item(index: i32) -> __il::Gc<__il::Il2CppObject> = "System.Collections.IList.get_Item";
            inst fn System_Collections_IList_set_Item(index: i32, value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IList.set_Item";
            inst fn System_Collections_IStructuralComparable_CompareTo(other: __il::Gc<__il::Il2CppObject>, comparer: __il::Gc<crate::System::Collections::IComparer>) -> i32 = "System.Collections.IStructuralComparable.CompareTo";
            inst fn System_Collections_IStructuralEquatable_Equals(other: __il::Gc<__il::Il2CppObject>, comparer: __il::Gc<crate::System::Collections::IEqualityComparer>) -> bool = "System.Collections.IStructuralEquatable.Equals";
            inst fn System_Collections_IStructuralEquatable_GetHashCode(comparer: __il::Gc<crate::System::Collections::IEqualityComparer>) -> i32 = "System.Collections.IStructuralEquatable.GetHashCode";
            static fn TrueForAll<T>(array: __il::Gc<__il::Il2CppArray<T>>, _cordl_match: __il::Gc<crate::System::Predicate_1<T>>) -> bool;
            static fn UnsafeCreateInstance_Il2CppArray2(elementType: __il::Gc<crate::System::Type>, lengths: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<crate::System::Array> = "UnsafeCreateInstance";
            static fn UnsafeCreateInstance_Il2CppArray_Il2CppArray0(elementType: __il::Gc<crate::System::Type>, lengths: __il::Gc<__il::Il2CppArray<i32>>, lowerBounds: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<crate::System::Array> = "UnsafeCreateInstance";
            static fn UnsafeCreateInstance_i32_i32_1(elementType: __il::Gc<crate::System::Type>, length1: i32, length2: i32) -> __il::Gc<crate::System::Array> = "UnsafeCreateInstance";
            static fn UnsafeLoad<T>(array: __il::Gc<__il::Il2CppArray<T>>, index: i32) -> T;
            static fn UnsafeMov<S, R>(instance: S) -> R;
            static fn UnsafeStore<T>(array: __il::Gc<__il::Il2CppArray<T>>, index: i32, value: T);
            inst fn _ctor() = ".ctor";
            inst fn get_IsFixedSize() -> bool;
            inst fn get_IsReadOnly() -> bool;
            inst fn get_IsSynchronized() -> bool;
            inst fn get_Length() -> i32;
            inst fn get_LongLength() -> i64;
            inst fn get_Rank() -> i32;
            inst fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Array+ArrayEnumerator")]
cordl_type! {
    #[il2cpp("System", "Array/ArrayEnumerator", feature = "System+Array+ArrayEnumerator")]
    class Array_ArrayEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
            crate::System::ICloneable,
        }
        fields {
            pub _array: __il::Gc<crate::System::Array>,
            pub _index: i32,
            pub _endIndex: i32,
        }
        methods {
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            inst fn MoveNext() -> bool;
            ctor fn New(array: __il::Gc<crate::System::Array>);
            inst fn Reset();
            inst fn _ctor(array: __il::Gc<crate::System::Array>) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Array+EmptyInternalEnumerator_1")]
cordl_type! {
    #[il2cpp("System", "Array/EmptyInternalEnumerator`1", feature = "System+Array+EmptyInternalEnumerator_1")]
    class Array_EmptyInternalEnumerator_1<T>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<T>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            ctor fn New();
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor() = ".ctor";
            inst fn get_Current() -> T;
        }
    }
}
#[cfg(feature = "cordl_class_System+Array+InternalEnumerator_1")]
cordl_type! {
    #[il2cpp("System", "Array/InternalEnumerator`1", feature = "System+Array+InternalEnumerator_1")]
    struct Array_InternalEnumerator_1<T> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<T>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub array: __il::Gc<crate::System::Array>,
            pub idx: i32,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(array: __il::Gc<crate::System::Array>) = ".ctor";
            inst fn get_Current() -> T;
        }
    }
}
#[cfg(feature = "cordl_class_System+Array+RawData")]
cordl_type! {
    #[il2cpp("System", "Array/RawData", feature = "System+Array+RawData")]
    class Array_RawData: __il::Il2CppObject {
        fields {
            pub Bounds: crate::System::IntPtr,
            pub Count: crate::System::IntPtr,
            pub Data: u8,
        }
    }
}
#[cfg(feature = "cordl_class_System+Array+SorterGenericArray")]
cordl_type! {
    #[il2cpp("System", "Array/SorterGenericArray", feature = "System+Array+SorterGenericArray")]
    struct Array_SorterGenericArray {
        fields {
            pub keys: __il::Gc<crate::System::Array>,
            pub items: __il::Gc<crate::System::Array>,
            pub comparer: __il::Gc<crate::System::Collections::IComparer>,
        }
        methods {
            inst fn DownHeap(i: i32, n: i32, lo: i32);
            inst fn Heapsort(lo: i32, hi: i32);
            inst fn InsertionSort(lo: i32, hi: i32);
            inst fn IntroSort(lo: i32, hi: i32, depthLimit: i32);
            inst fn IntrospectiveSort(left: i32, length: i32);
            inst fn PickPivotAndPartition(lo: i32, hi: i32) -> i32;
            inst fn Sort(left: i32, length: i32);
            inst fn Swap(i: i32, j: i32);
            inst fn SwapIfGreaterWithItems(a: i32, b: i32);
            inst fn _ctor(keys: __il::Gc<crate::System::Array>, items: __il::Gc<crate::System::Array>, comparer: __il::Gc<crate::System::Collections::IComparer>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Array+SorterObjectArray")]
cordl_type! {
    #[il2cpp("System", "Array/SorterObjectArray", feature = "System+Array+SorterObjectArray")]
    struct Array_SorterObjectArray {
        fields {
            pub keys: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub items: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub comparer: __il::Gc<crate::System::Collections::IComparer>,
        }
        methods {
            inst fn DownHeap(i: i32, n: i32, lo: i32);
            inst fn Heapsort(lo: i32, hi: i32);
            inst fn InsertionSort(lo: i32, hi: i32);
            inst fn IntroSort(lo: i32, hi: i32, depthLimit: i32);
            inst fn IntrospectiveSort(left: i32, length: i32);
            inst fn PickPivotAndPartition(lo: i32, hi: i32) -> i32;
            inst fn Sort(left: i32, length: i32);
            inst fn Swap(i: i32, j: i32);
            inst fn SwapIfGreaterWithItems(a: i32, b: i32);
            inst fn _ctor(keys: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, items: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, comparer: __il::Gc<crate::System::Collections::IComparer>) = ".ctor";
        }
    }
}
