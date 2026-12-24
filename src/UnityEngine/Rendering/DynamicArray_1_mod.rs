use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DynamicArray_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DynamicArray`1", feature = "UnityEngine+Rendering+DynamicArray_1")]
    class DynamicArray_1<T>: __il::Il2CppObject {
        fields {
            pub m_Array: __il::Gc<__il::Il2CppArray<T>>,
            pub _size_k__BackingField: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+DynamicArray_1+Iterator")]
            pub Iterator = crate::UnityEngine::Rendering::DynamicArray_1_Iterator<T>;
            #[cfg(feature = "UnityEngine+Rendering+DynamicArray_1+RangeEnumerable")]
            pub RangeEnumerable = crate::UnityEngine::Rendering::DynamicArray_1_RangeEnumerable<T>;
            #[cfg(feature = "UnityEngine+Rendering+DynamicArray_1+SortComparer")]
            pub SortComparer = crate::UnityEngine::Rendering::DynamicArray_1_SortComparer<T>;
        }
        methods {
            inst fn Add(value: __il::ByRef<T>) -> i32;
            inst fn AddRange(array: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<T>>);
            inst fn BumpVersion();
            inst fn Clear();
            inst fn Contains(item: T) -> bool;
            inst fn FindIndex_Predicate_1_1(_cordl_match: __il::Gc<crate::System::Predicate_1<T>>) -> i32 = "FindIndex";
            inst fn FindIndex_i32_i32_Predicate_1_0(startIndex: i32, count: i32, _cordl_match: __il::Gc<crate::System::Predicate_1<T>>) -> i32 = "FindIndex";
            inst fn GetEnumerator() -> crate::UnityEngine::Rendering::DynamicArray_1_Iterator<T>;
            inst fn IndexOf_T2(item: T) -> i32 = "IndexOf";
            inst fn IndexOf_i32_1(item: T, index: i32) -> i32 = "IndexOf";
            inst fn IndexOf_i32_i32_0(item: T, index: i32, count: i32) -> i32 = "IndexOf";
            inst fn Insert(index: i32, item: T);
            ctor fn New_0();
            ctor fn New_DynamicArray_1_3(deepCopy: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<T>>);
            ctor fn New_i32_1(_cordl_size: i32);
            ctor fn New_i32__cordl_bool2(capacity: i32, resize: bool);
            inst fn Remove(item: T) -> bool;
            inst fn RemoveAt(index: i32);
            inst fn RemoveRange(index: i32, count: i32);
            inst fn Reserve(newCapacity: i32, keepContent: bool);
            inst fn Resize(newSize: i32, keepContent: bool);
            inst fn ResizeAndClear(newSize: i32);
            inst fn SubRange(first: i32, numItems: i32) -> crate::UnityEngine::Rendering::DynamicArray_1_RangeEnumerable<T>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_DynamicArray_1_3(deepCopy: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<T>>) = ".ctor";
            inst fn _ctor_i32_1(_cordl_size: i32) = ".ctor";
            inst fn _ctor_i32__cordl_bool2(capacity: i32, resize: bool) = ".ctor";
            inst fn get_Item(index: i32) -> T as __il::ByRefMut<T>;
            inst fn get_capacity() -> i32;
            inst fn get_size() -> i32;
            static fn op_Implicit_DynamicArray_1_0(array: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<T>>) -> __il::Gc<__il::Il2CppArray<T>> = "op_Implicit";
            static fn op_Implicit_DynamicArray_1_1(array: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<T>>) -> crate::System::ReadOnlySpan_1<T> = "op_Implicit";
            static fn op_Implicit_DynamicArray_1_2(array: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<T>>) -> crate::System::Span_1<T> = "op_Implicit";
            inst fn set_size(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DynamicArray_1+Iterator")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DynamicArray`1/Iterator", feature = "UnityEngine+Rendering+DynamicArray_1+Iterator")]
    struct DynamicArray_1_Iterator<T> {
        fields {
            pub owner: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<T>>,
            pub index: i32,
        }
        methods {
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn _ctor(setOwner: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<T>>) = ".ctor";
            inst fn get_Current() -> T as __il::ByRefMut<T>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DynamicArray_1+RangeEnumerable")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DynamicArray`1/RangeEnumerable", feature = "UnityEngine+Rendering+DynamicArray_1+RangeEnumerable")]
    struct DynamicArray_1_RangeEnumerable<T> {
        fields {
            pub iterator: crate::UnityEngine::Rendering::DynamicArray_1_RangeEnumerable_RangeIterator<T>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+DynamicArray_1+RangeEnumerable+RangeIterator")]
            pub RangeIterator = crate::UnityEngine::Rendering::DynamicArray_1_RangeEnumerable_RangeIterator<T>;
        }
        methods {
            inst fn GetEnumerator() -> crate::UnityEngine::Rendering::DynamicArray_1_RangeEnumerable_RangeIterator<T>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DynamicArray_1+RangeEnumerable+RangeIterator")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DynamicArray`1/RangeEnumerable/RangeIterator", feature = "UnityEngine+Rendering+DynamicArray_1+RangeEnumerable+RangeIterator")]
    struct DynamicArray_1_RangeEnumerable_RangeIterator<T> {
        fields {
            pub owner: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<T>>,
            pub index: i32,
            pub first: i32,
            pub last: i32,
        }
        methods {
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn _ctor(setOwner: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<T>>, first: i32, numItems: i32) = ".ctor";
            inst fn get_Current() -> T as __il::ByRefMut<T>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DynamicArray_1+SortComparer")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DynamicArray`1/SortComparer", feature = "UnityEngine+Rendering+DynamicArray_1+SortComparer")]
    class DynamicArray_1_SortComparer<T>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(x: T, y: T, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(13) fn Invoke(x: T, y: T) -> i32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
