use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeParallelHashMapExtensions")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeParallelHashMapExtensions", feature = "Unity+Collections+NativeParallelHashMapExtensions")]
    class NativeParallelHashMapExtensions: __il::Il2CppObject {
        methods {
            static fn GetUniqueKeyArray_NativeParallelMultiHashMap_2_1<TKey, TValue>(container: crate::Unity::Collections::NativeParallelMultiHashMap_2<TKey, TValue>, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::System::ValueTuple_2<crate::Unity::Collections::NativeArray_1<TKey>, i32> = "GetUniqueKeyArray";
            static fn GetUniqueKeyArray_UnsafeParallelMultiHashMap_2_0<TKey, TValue>(container: crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelMultiHashMap_2<TKey, TValue>, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::System::ValueTuple_2<crate::Unity::Collections::NativeArray_1<TKey>, i32> = "GetUniqueKeyArray";
            static fn GetUnsafeBucketData_NativeParallelHashMap_2_0<TKey, TValue>(container: crate::Unity::Collections::NativeParallelHashMap_2<TKey, TValue>) -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashMapBucketData = "GetUnsafeBucketData";
            static fn GetUnsafeBucketData_NativeParallelMultiHashMap_2_1<TKey, TValue>(container: crate::Unity::Collections::NativeParallelMultiHashMap_2<TKey, TValue>) -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashMapBucketData = "GetUnsafeBucketData";
            static fn Remove<TKey, TValue>(container: crate::Unity::Collections::NativeParallelMultiHashMap_2<TKey, TValue>, key: TKey, value: TValue);
            static fn Unique<T>(array: crate::Unity::Collections::NativeArray_1<T>) -> i32;
        }
    }
}
