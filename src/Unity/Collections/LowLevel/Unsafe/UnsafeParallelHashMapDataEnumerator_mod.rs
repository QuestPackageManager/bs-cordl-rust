use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMapDataEnumerator"
)]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeParallelHashMapDataEnumerator", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMapDataEnumerator")]
    struct UnsafeParallelHashMapDataEnumerator {
        fields {
            pub m_Buffer: __il::Gc<__il::Il2CppObject>,
            pub m_Index: i32,
            pub m_BucketIndex: i32,
            pub m_NextIndex: i32,
        }
        methods {
            inst fn GetCurrent<TKey, TValue>() -> crate::Unity::Collections::LowLevel::Unsafe::KeyValue_2<TKey, TValue>;
            inst fn GetCurrentKey<TKey>() -> TKey;
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn _ctor(data: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
