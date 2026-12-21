use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMap_2")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeParallelHashMap`2", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMap_2")]
    struct UnsafeParallelHashMap_2<TKey, TValue> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<crate::Unity::Collections::LowLevel::Unsafe::KeyValue_2<TKey, TValue>>,
            crate::System::Collections::IEnumerable,
            crate::System::IDisposable,
            crate::Unity::Collections::INativeDisposable,
        }
        fields {
            pub m_Buffer: __il::Gc<__il::Il2CppObject>,
            pub m_AllocatorLabel: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
        }
        consts {
            MaxCapacity: i32 = 1073741823i32;
        }
        types {
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMap_2+Enumerator")]
            pub Enumerator = crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashMap_2_Enumerator<TKey, TValue>;
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMap_2+ParallelWriter")]
            pub ParallelWriter = crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashMap_2_ParallelWriter<TKey, TValue>;
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMap_2+ReadOnly")]
            pub ReadOnly = crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashMap_2_ReadOnly<TKey, TValue>;
        }
        methods {
            inst fn Add(key: TKey, item: TValue);
            inst fn AsParallelWriter() -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashMap_2_ParallelWriter<TKey, TValue>;
            inst fn AsReadOnly() -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashMap_2_ReadOnly<TKey, TValue>;
            inst fn Clear();
            inst fn ContainsKey(key: TKey) -> bool;
            inst fn Count() -> i32;
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose_JobHandle1(inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "Dispose";
            inst fn GetEnumerator() -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashMap_2_Enumerator<TKey, TValue>;
            inst fn GetKeyArray(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeArray_1<TKey>;
            inst fn GetKeyValueArrays(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeKeyValueArrays_2<TKey, TValue>;
            inst fn GetValueArray(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeArray_1<TValue>;
            inst fn Remove(key: TKey) -> bool;
            inst fn System_Collections_Generic_IEnumerable_Unity_Collections_LowLevel_Unsafe_KeyValue_TKey_TValue___GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::Unity::Collections::LowLevel::Unsafe::KeyValue_2<TKey, TValue>>> = "System.Collections.Generic.IEnumerable<Unity.Collections.LowLevel.Unsafe.KeyValue<TKey,TValue>>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn ThrowAtMaxCapacity();
            static fn ThrowKeyAlreadyAdded(key: __il::ByRef<TKey>);
            inst fn TryAdd(key: TKey, item: TValue) -> bool;
            inst fn TryGetValue(key: TKey, item: __il::ByRefMut<TValue>) -> bool;
            inst fn _ctor(capacity: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_IsCreated() -> bool;
            inst fn get_IsEmpty() -> bool;
            inst fn get_Item(key: TKey) -> TValue;
            inst fn set_Capacity(value: i32);
            inst fn set_Item(key: TKey, value: TValue);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMap_2+Enumerator")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeParallelHashMap`2/Enumerator", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMap_2+Enumerator")]
    struct UnsafeParallelHashMap_2_Enumerator<TKey, TValue> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<crate::Unity::Collections::LowLevel::Unsafe::KeyValue_2<TKey, TValue>>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_Enumerator: crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashMapDataEnumerator,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn get_Current() -> crate::Unity::Collections::LowLevel::Unsafe::KeyValue_2<TKey, TValue>;
        }
    }
}
#[cfg(
    feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMap_2+ParallelWriter"
)]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeParallelHashMap`2/ParallelWriter", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMap_2+ParallelWriter")]
    struct UnsafeParallelHashMap_2_ParallelWriter<TKey, TValue> {
        fields {
            pub m_Buffer: __il::Gc<__il::Il2CppObject>,
            pub m_ThreadIndex: i32,
        }
        methods {
            inst fn Add_TKey_TValue0(key: TKey, item: TValue) = "Add";
            inst fn Add_i32_1(key: TKey, item: TValue, threadIndexOverride: i32) = "Add";
            inst fn TryAdd_TKey_TValue0(key: TKey, item: TValue) -> bool = "TryAdd";
            inst fn TryAdd_i32_1(key: TKey, item: TValue, threadIndexOverride: i32) -> bool = "TryAdd";
            inst fn get_Capacity() -> i32;
            inst fn get_ThreadIndex() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMap_2+ReadOnly")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeParallelHashMap`2/ReadOnly", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMap_2+ReadOnly")]
    struct UnsafeParallelHashMap_2_ReadOnly<TKey, TValue> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<crate::Unity::Collections::LowLevel::Unsafe::KeyValue_2<TKey, TValue>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub m_HashMapData: crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashMap_2<TKey, TValue>,
        }
        methods {
            inst fn ContainsKey(key: TKey) -> bool;
            inst fn Count() -> i32;
            inst fn GetEnumerator() -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashMap_2_Enumerator<TKey, TValue>;
            inst fn GetKeyArray(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeArray_1<TKey>;
            inst fn GetKeyValueArrays(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeKeyValueArrays_2<TKey, TValue>;
            inst fn GetValueArray(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeArray_1<TValue>;
            inst fn System_Collections_Generic_IEnumerable_Unity_Collections_LowLevel_Unsafe_KeyValue_TKey_TValue___GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::Unity::Collections::LowLevel::Unsafe::KeyValue_2<TKey, TValue>>> = "System.Collections.Generic.IEnumerable<Unity.Collections.LowLevel.Unsafe.KeyValue<TKey,TValue>>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn ThrowKeyNotPresent(key: TKey);
            inst fn TryGetValue(key: TKey, item: __il::ByRefMut<TValue>) -> bool;
            inst fn _ctor(hashMapData: crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashMap_2<TKey, TValue>) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_IsCreated() -> bool;
            inst fn get_IsEmpty() -> bool;
            inst fn get_Item(key: TKey) -> TValue;
        }
    }
}
