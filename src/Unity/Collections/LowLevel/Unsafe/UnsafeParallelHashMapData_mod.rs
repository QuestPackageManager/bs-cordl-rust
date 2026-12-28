use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMapData")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeParallelHashMapData", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMapData")]
    struct UnsafeParallelHashMapData, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<48, u64>,
        }
        accessors {
            safe fn values, set_values: __il::Gc<__il::Il2CppObject> = 0x0;
            safe fn keys, set_keys: __il::Gc<__il::Il2CppObject> = 0x8;
            safe fn next, set_next: __il::Gc<__il::Il2CppObject> = 0x10;
            safe fn buckets, set_buckets: __il::Gc<__il::Il2CppObject> = 0x18;
            safe fn keyCapacity, set_keyCapacity: i32 = 0x20;
            safe fn bucketCapacityMask, set_bucketCapacityMask: i32 = 0x24;
            safe fn allocatedIndexLength, set_allocatedIndexLength: i32 = 0x28;
        }
        consts {
            IntsPerCacheLine: i32 = 16i32;
            kFirstFreeTLSOffset: i32 = 64i32;
            kMaxCapacity: i32 = 1073741823i32;
        }
        methods {
            static fn AllocateHashMap<TKey, TValue>(length: i32, bucketLength: i64, label: crate::Unity::Collections::AllocatorManager_AllocatorHandle, outBuf: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>);
            static fn CalculateDataSize<TKey, TValue>(length: i32, bucketLength: i64, keyOffset: __il::ByRefMut<i64>, nextOffset: __il::ByRefMut<i64>, bucketOffset: __il::ByRefMut<i64>) -> i64;
            static fn CheckCapacity(capacity: i32);
            static fn CheckHashMapReallocateDoesNotShrink(data: __il::Gc<__il::Il2CppObject>, newCapacity: i32);
            static fn DeallocateHashMap(data: __il::Gc<__il::Il2CppObject>, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle);
            inst fn GetBucketData() -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashMapBucketData;
            static fn GetBucketSize(capacity: i32) -> i64;
            static fn GetCount(data: __il::Gc<__il::Il2CppObject>) -> i32;
            static fn GetKeyArray<TKey>(data: __il::Gc<__il::Il2CppObject>, result: crate::Unity::Collections::NativeArray_1<TKey>);
            static fn GetKeyValueArrays<TKey, TValue>(data: __il::Gc<__il::Il2CppObject>, result: crate::Unity::Collections::NativeKeyValueArrays_2<TKey, TValue>);
            static fn GetValueArray<TValue>(data: __il::Gc<__il::Il2CppObject>, result: crate::Unity::Collections::NativeArray_1<TValue>);
            static fn GrowCapacity(capacity: i32) -> i32;
            static fn IsEmpty(data: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn MoveNext(data: __il::Gc<__il::Il2CppObject>, bucketIndex: __il::ByRefMut<i32>, nextIndex: __il::ByRefMut<i32>, index: __il::ByRefMut<i32>) -> bool;
            static fn MoveNextSearch(data: __il::Gc<__il::Il2CppObject>, bucketIndex: __il::ByRefMut<i32>, nextIndex: __il::ByRefMut<i32>, index: __il::ByRefMut<i32>) -> bool;
            static fn ReallocateHashMap<TKey, TValue>(data: __il::Gc<__il::Il2CppObject>, newCapacity: i32, newBucketCapacity: i64, label: crate::Unity::Collections::AllocatorManager_AllocatorHandle);
            inst fn get_firstFreeTLS() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
