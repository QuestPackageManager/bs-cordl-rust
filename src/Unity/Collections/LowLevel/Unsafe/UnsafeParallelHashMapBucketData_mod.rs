use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMapBucketData")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeParallelHashMapBucketData", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMapBucketData")]
    struct UnsafeParallelHashMapBucketData {
        fields {
            pub values: __il::Gc<__il::Il2CppObject>,
            pub keys: __il::Gc<__il::Il2CppObject>,
            pub next: __il::Gc<__il::Il2CppObject>,
            pub buckets: __il::Gc<__il::Il2CppObject>,
            pub bucketCapacityMask: i32,
        }
        methods {
            inst fn _ctor(v: __il::Gc<__il::Il2CppObject>, k: __il::Gc<__il::Il2CppObject>, n: __il::Gc<__il::Il2CppObject>, b: __il::Gc<__il::Il2CppObject>, bcm: i32) = ".ctor";
        }
    }
}
