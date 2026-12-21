use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+HashMapHelper_1")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "HashMapHelper`1", feature = "Unity+Collections+LowLevel+Unsafe+HashMapHelper_1")]
    struct HashMapHelper_1<TKey> {
        fields {
            pub Ptr: __il::Gc<__il::Il2CppObject>,
            pub Keys: __il::Gc<__il::Il2CppObject>,
            pub Next: __il::Gc<__il::Il2CppObject>,
            pub Buckets: __il::Gc<__il::Il2CppObject>,
            pub Count: i32,
            pub Capacity: i32,
            pub Log2MinGrowth: i32,
            pub BucketCapacity: i32,
            pub AllocatedIndex: i32,
            pub FirstFreeIdx: i32,
            pub SizeOfTValue: i32,
            pub Allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
        }
        consts {
            kMaxCapacity: i32 = 536870912i32;
            kMinCapacity: i32 = 256i32;
        }
        types {
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+HashMapHelper_1+Enumerator")]
            pub Enumerator = crate::Unity::Collections::LowLevel::Unsafe::HashMapHelper_1_Enumerator<TKey>;
        }
        methods {
            static fn Alloc(capacity: i32, sizeOfValueT: i32, minGrowth: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> __il::Gc<__il::Il2CppObject>;
            inst fn CalcCapacityCeilPow2(capacity: i32) -> i32;
            static fn CalculateDataSize(capacity: i32, bucketCapacity: i32, sizeOfTValue: i32, outKeyOffset: __il::ByRefMut<i64>, outNextOffset: __il::ByRefMut<i64>, outBucketOffset: __il::ByRefMut<i64>) -> i64;
            static fn CheckCapacity(capacity: i32);
            inst fn CheckIndexOutOfBounds(idx: i32);
            inst fn Clear();
            inst fn Dispose();
            inst fn Find(key: TKey) -> i32;
            static fn Free(data: __il::Gc<__il::Il2CppObject>);
            inst fn GetBucket(key: __il::ByRef<TKey>) -> i32;
            static fn GetBucketSize(capacity: i32) -> i32;
            inst fn GetCount() -> i32;
            inst fn GetKeyArray(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeArray_1<TKey>;
            inst fn GetKeyValueArrays<TValue>(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeKeyValueArrays_2<TKey, TValue>;
            inst fn GetValueArray<TValue>(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::NativeArray_1<TValue>;
            inst fn Init(capacity: i32, sizeOfValueT: i32, minGrowth: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle);
            inst fn MoveNext(bucketIndex: __il::ByRefMut<i32>, nextIndex: __il::ByRefMut<i32>, index: __il::ByRefMut<i32>) -> bool;
            inst fn MoveNextSearch(bucketIndex: __il::ByRefMut<i32>, nextIndex: __il::ByRefMut<i32>, index: __il::ByRefMut<i32>) -> bool;
            inst fn Resize(newCapacity: i32);
            inst fn ResizeExact(newCapacity: i32, newBucketCapacity: i32);
            inst fn TrimExcess();
            inst fn TryAdd(key: __il::ByRef<TKey>) -> i32;
            inst fn TryGetValue<TValue>(key: TKey, item: __il::ByRefMut<TValue>) -> bool;
            inst fn TryRemove(key: TKey) -> i32;
            inst fn get_IsCreated() -> bool;
            inst fn get_IsEmpty() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+HashMapHelper_1+Enumerator")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "HashMapHelper`1/Enumerator", feature = "Unity+Collections+LowLevel+Unsafe+HashMapHelper_1+Enumerator")]
    struct HashMapHelper_1_Enumerator<TKey> {
        fields {
            pub m_Data: __il::Gc<__il::Il2CppObject>,
            pub m_Index: i32,
            pub m_BucketIndex: i32,
            pub m_NextIndex: i32,
        }
        methods {
            inst fn GetCurrent<TValue>() -> crate::Unity::Collections::KVPair_2<TKey, TValue>;
            inst fn GetCurrentKey() -> TKey;
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn _ctor(data: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
