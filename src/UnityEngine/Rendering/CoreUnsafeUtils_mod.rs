use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CoreUnsafeUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CoreUnsafeUtils", feature = "UnityEngine+Rendering+CoreUnsafeUtils")]
    class CoreUnsafeUtils: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Rendering+CoreUnsafeUtils+DefaultKeyGetter_1")]
            pub DefaultKeyGetter_1<T> = crate::UnityEngine::Rendering::CoreUnsafeUtils_DefaultKeyGetter_1<T>;
            #[cfg(feature = "UnityEngine+Rendering+CoreUnsafeUtils+FixedBufferStringQueue")]
            pub FixedBufferStringQueue = crate::UnityEngine::Rendering::CoreUnsafeUtils_FixedBufferStringQueue;
            #[cfg(feature = "UnityEngine+Rendering+CoreUnsafeUtils+IKeyGetter_2")]
            IKeyGetter_2<TValue, TKey> = crate::UnityEngine::Rendering::CoreUnsafeUtils_IKeyGetter_2<TValue, TKey>;
            #[cfg(feature = "UnityEngine+Rendering+CoreUnsafeUtils+UintKeyGetter")]
            pub UintKeyGetter = crate::UnityEngine::Rendering::CoreUnsafeUtils_UintKeyGetter;
            #[cfg(feature = "UnityEngine+Rendering+CoreUnsafeUtils+UlongKeyGetter")]
            pub UlongKeyGetter = crate::UnityEngine::Rendering::CoreUnsafeUtils_UlongKeyGetter;
        }
        methods {
            static fn CalculateRadixParams(radixBits: i32, bitStates: __il::ByRefMut<i32>);
            static fn CalculateRadixSortSupportArrays(bitStates: i32, arrayLength: i32, supportArray: __il::Gc<__il::Il2CppObject>, bucketIndices: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, bucketSizes: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, bucketPrefix: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, arrayOutput: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>);
            static fn CalculateRadixSupportSize(bitStates: i32, arrayLength: i32) -> i32;
            static fn CombineHashes_i32_Il2CppObject_Il2CppObject0<TValue, TGetter>(count: i32, hashes: __il::Gc<__il::Il2CppObject>, outHash: __il::Gc<__il::Il2CppObject>) = "CombineHashes";
            static fn CombineHashes_i32_Il2CppObject_Il2CppObject1(count: i32, hashes: __il::Gc<__il::Il2CppObject>, outHash: __il::Gc<__il::Il2CppObject>) = "CombineHashes";
            static fn CompareHashes_i32_Il2CppObject_i32_Il2CppObject_Il2CppObject_Il2CppObject_ByRefMut_ByRefMut0<TOldValue, TOldGetter, TNewValue, TNewGetter>(oldHashCount: i32, oldHashes: __il::Gc<__il::Il2CppObject>, newHashCount: i32, newHashes: __il::Gc<__il::Il2CppObject>, addIndices: __il::Gc<__il::Il2CppObject>, removeIndices: __il::Gc<__il::Il2CppObject>, addCount: __il::ByRefMut<i32>, remCount: __il::ByRefMut<i32>) -> i32 = "CompareHashes";
            static fn CompareHashes_i32_Il2CppObject_i32_Il2CppObject_Il2CppObject_Il2CppObject_ByRefMut_ByRefMut1(oldHashCount: i32, oldHashes: __il::Gc<__il::Il2CppObject>, newHashCount: i32, newHashes: __il::Gc<__il::Il2CppObject>, addIndices: __il::Gc<__il::Il2CppObject>, removeIndices: __il::Gc<__il::Il2CppObject>, addCount: __il::ByRefMut<i32>, remCount: __il::ByRefMut<i32>) -> i32 = "CompareHashes";
            static fn CopyTo_Il2CppArray1<T>(list: __il::Gc<__il::Il2CppArray<T>>, dest: __il::Gc<__il::Il2CppObject>, count: i32) = "CopyTo";
            static fn CopyTo_List_1_0<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>, dest: __il::Gc<__il::Il2CppObject>, count: i32) = "CopyTo";
            static fn HaveDuplicates(arr: __il::Gc<__il::Il2CppArray<i32>>) -> bool;
            static fn IndexOf<T>(data: __il::Gc<__il::Il2CppObject>, count: i32, v: T) -> i32;
            static fn InsertionSort_Il2CppArray1(arr: __il::Gc<__il::Il2CppArray<u32>>, sortSize: i32) = "InsertionSort";
            static fn InsertionSort_Il2CppObject0(arr: __il::Gc<__il::Il2CppObject>, length: i32) = "InsertionSort";
            static fn InsertionSort_NativeArray_1_2(arr: crate::Unity::Collections::NativeArray_1<u32>, sortSize: i32) = "InsertionSort";
            static fn MergeSort_Il2CppArray_i32_ByRefMut1(arr: __il::Gc<__il::Il2CppArray<u32>>, sortSize: i32, supportArray: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u32>>>) = "MergeSort";
            static fn MergeSort_Il2CppObject_Il2CppObject_i32_0(array: __il::Gc<__il::Il2CppObject>, support: __il::Gc<__il::Il2CppObject>, length: i32) = "MergeSort";
            static fn MergeSort_NativeArray_1_i32_ByRefMut2(arr: crate::Unity::Collections::NativeArray_1<u32>, sortSize: i32, supportArray: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<u32>>) = "MergeSort";
            static fn Partition<TValue, TKey, TGetter>(data: __il::Gc<__il::Il2CppObject>, left: i32, right: i32) -> i32;
            static fn QuickSort_Il2CppArray_i32_i32_0(arr: __il::Gc<__il::Il2CppArray<u32>>, left: i32, right: i32) = "QuickSort";
            static fn QuickSort_Il2CppArray_i32_i32_1(arr: __il::Gc<__il::Il2CppArray<u64>>, left: i32, right: i32) = "QuickSort";
            static fn QuickSort_Il2CppObject_i32_i32_4<TValue, TKey, TGetter>(data: __il::Gc<__il::Il2CppObject>, left: i32, right: i32) = "QuickSort";
            static fn QuickSort_i32_Il2CppObject2<T>(count: i32, data: __il::Gc<__il::Il2CppObject>) = "QuickSort";
            static fn QuickSort_i32_Il2CppObject3<TValue, TKey, TGetter>(count: i32, data: __il::Gc<__il::Il2CppObject>) = "QuickSort";
            static fn RadixSort_Il2CppArray_i32_ByRefMut1(arr: __il::Gc<__il::Il2CppArray<u32>>, sortSize: i32, supportArray: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u32>>>, radixBits: i32) = "RadixSort";
            static fn RadixSort_Il2CppObject_Il2CppObject_i32_i32_0(array: __il::Gc<__il::Il2CppObject>, support: __il::Gc<__il::Il2CppObject>, radixBits: i32, bitStates: i32, length: i32) = "RadixSort";
            static fn RadixSort_NativeArray_1_i32_ByRefMut2(array: crate::Unity::Collections::NativeArray_1<u32>, sortSize: i32, supportArray: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<u32>>, radixBits: i32) = "RadixSort";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CoreUnsafeUtils+DefaultKeyGetter_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CoreUnsafeUtils/DefaultKeyGetter`1", feature = "UnityEngine+Rendering+CoreUnsafeUtils+DefaultKeyGetter_1")]
    struct CoreUnsafeUtils_DefaultKeyGetter_1<T>, default = zeroed {
        implements {
            crate::UnityEngine::Rendering::CoreUnsafeUtils_IKeyGetter_2<T, T>,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Get(v: __il::ByRefMut<T>) -> T;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CoreUnsafeUtils+FixedBufferStringQueue")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CoreUnsafeUtils/FixedBufferStringQueue", feature = "UnityEngine+Rendering+CoreUnsafeUtils+FixedBufferStringQueue")]
    struct CoreUnsafeUtils_FixedBufferStringQueue {
        fields {
            pub m_ReadCursor: __il::Gc<__il::Il2CppObject>,
            pub m_WriteCursor: __il::Gc<__il::Il2CppObject>,
            pub m_BufferEnd: __il::Gc<__il::Il2CppObject>,
            pub m_BufferStart: __il::Gc<__il::Il2CppObject>,
            pub m_BufferLength: i32,
            pub _Count_k__BackingField: i32,
        }
        methods {
            inst fn Clear();
            inst fn TryPop(v: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn TryPush(v: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn _ctor(ptr: __il::Gc<__il::Il2CppObject>, length: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn set_Count(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CoreUnsafeUtils+IKeyGetter_2")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CoreUnsafeUtils/IKeyGetter`2", feature = "UnityEngine+Rendering+CoreUnsafeUtils+IKeyGetter_2")]
    interface CoreUnsafeUtils_IKeyGetter_2<TValue, TKey>, contract = CoreUnsafeUtils_IKeyGetter_2_Methods {
        methods {
            virtual(0) fn Get(v: __il::ByRefMut<TValue>) -> TKey;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CoreUnsafeUtils+UintKeyGetter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CoreUnsafeUtils/UintKeyGetter", feature = "UnityEngine+Rendering+CoreUnsafeUtils+UintKeyGetter")]
    struct CoreUnsafeUtils_UintKeyGetter, default = zeroed {
        implements {
            crate::UnityEngine::Rendering::CoreUnsafeUtils_IKeyGetter_2<u32, u32>,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Get(v: __il::ByRefMut<u32>) -> u32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CoreUnsafeUtils+UlongKeyGetter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CoreUnsafeUtils/UlongKeyGetter", feature = "UnityEngine+Rendering+CoreUnsafeUtils+UlongKeyGetter")]
    struct CoreUnsafeUtils_UlongKeyGetter, default = zeroed {
        implements {
            crate::UnityEngine::Rendering::CoreUnsafeUtils_IKeyGetter_2<u64, u64>,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Get(v: __il::ByRefMut<u64>) -> u64;
        }
    }
}
