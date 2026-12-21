use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeHashMap_2")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeHashMap`2", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeHashMap_2")]
    struct UnsafeHashMap_2<TKey, TValue> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<crate::Unity::Collections::KVPair_2<TKey, TValue>>,
            crate::System::Collections::IEnumerable,
            crate::System::IDisposable,
            crate::Unity::Collections::INativeDisposable,
        }
        fields {
            pub m_Data: crate::Unity::Collections::LowLevel::Unsafe::HashMapHelper_1<TKey>,
        }
        consts {
            MaxCapacity: i32 = 536870912i32;
        }
        types {
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafeHashMap_2+Enumerator")]
            pub Enumerator = crate::Unity::Collections::LowLevel::Unsafe::UnsafeHashMap_2_Enumerator<TKey, TValue>;
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafeHashMap_2+ReadOnly")]
            pub ReadOnly = crate::Unity::Collections::LowLevel::Unsafe::UnsafeHashMap_2_ReadOnly<TKey, TValue>;
        }
        methods {
            inst fn Add(key: TKey, item: TValue);
            inst fn AsReadOnly() -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeHashMap_2_ReadOnly<TKey, TValue>;
            inst fn Clear();
            inst fn ContainsKey(key: TKey) -> bool;
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose_JobHandle1(inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "Dispose";
            inst fn GetEnumerator() -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeHashMap_2_Enumerator<TKey, TValue>;
            inst fn GetKeyArray(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeArray_1<TKey>;
            inst fn GetKeyValueArrays(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeKeyValueArrays_2<TKey, TValue>;
            inst fn GetValueArray(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeArray_1<TValue>;
            inst fn Remove(key: TKey) -> bool;
            inst fn System_Collections_Generic_IEnumerable_Unity_Collections_KVPair_TKey_TValue___GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::Unity::Collections::KVPair_2<TKey, TValue>>> = "System.Collections.Generic.IEnumerable<Unity.Collections.KVPair<TKey,TValue>>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn ThrowAtMaxCapacity();
            inst fn ThrowKeyAlreadyAdded(key: TKey);
            inst fn ThrowKeyNotPresent(key: TKey);
            inst fn TrimExcess();
            inst fn TryAdd(key: TKey, item: TValue) -> bool;
            inst fn TryGetValue(key: TKey, item: __il::ByRefMut<TValue>) -> bool;
            inst fn _ctor(initialCapacity: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_Count() -> i32;
            inst fn get_IsCreated() -> bool;
            inst fn get_IsEmpty() -> bool;
            inst fn get_Item(key: TKey) -> TValue;
            inst fn set_Capacity(value: i32);
            inst fn set_Item(key: TKey, value: TValue);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeHashMap_2+Enumerator")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeHashMap`2/Enumerator", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeHashMap_2+Enumerator")]
    struct UnsafeHashMap_2_Enumerator<TKey, TValue> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<crate::Unity::Collections::KVPair_2<TKey, TValue>>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_Enumerator: crate::Unity::Collections::LowLevel::Unsafe::HashMapHelper_1_Enumerator<TKey>,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn get_Current() -> crate::Unity::Collections::KVPair_2<TKey, TValue>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeHashMap_2+ReadOnly")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeHashMap`2/ReadOnly", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeHashMap_2+ReadOnly")]
    struct UnsafeHashMap_2_ReadOnly<TKey, TValue> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<crate::Unity::Collections::KVPair_2<TKey, TValue>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub m_Data: crate::Unity::Collections::LowLevel::Unsafe::HashMapHelper_1<TKey>,
        }
        methods {
            inst fn ContainsKey(key: TKey) -> bool;
            inst fn GetEnumerator() -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeHashMap_2_Enumerator<TKey, TValue>;
            inst fn GetKeyArray(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeArray_1<TKey>;
            inst fn GetKeyValueArrays(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeKeyValueArrays_2<TKey, TValue>;
            inst fn GetValueArray(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeArray_1<TValue>;
            inst fn System_Collections_Generic_IEnumerable_Unity_Collections_KVPair_TKey_TValue___GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::Unity::Collections::KVPair_2<TKey, TValue>>> = "System.Collections.Generic.IEnumerable<Unity.Collections.KVPair<TKey,TValue>>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn TryGetValue(key: TKey, item: __il::ByRefMut<TValue>) -> bool;
            inst fn _ctor(data: __il::ByRefMut<crate::Unity::Collections::LowLevel::Unsafe::HashMapHelper_1<TKey>>) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_Count() -> i32;
            inst fn get_IsCreated() -> bool;
            inst fn get_IsEmpty() -> bool;
            inst fn get_Item(key: TKey) -> TValue;
        }
    }
}
