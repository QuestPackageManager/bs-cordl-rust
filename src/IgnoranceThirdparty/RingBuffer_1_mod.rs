use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IgnoranceThirdparty+RingBuffer_1")]
cordl_type! {
    #[il2cpp("IgnoranceThirdparty", "RingBuffer`1", feature = "IgnoranceThirdparty+RingBuffer_1")]
    class RingBuffer_1<T>: __il::Il2CppObject {
        fields {
            pub _entries: __il::Gc<__il::Il2CppArray<T>>,
            pub _modMask: i32,
            pub _consumerCursor: crate::IgnoranceThirdparty::Volatile_PaddedLong,
            pub _producerCursor: crate::IgnoranceThirdparty::Volatile_PaddedLong,
        }
        methods {
            inst fn Dequeue() -> T;
            inst fn Enqueue(item: T);
            ctor fn New(capacity: i32);
            static fn NextPowerOfTwo(x: i32) -> i32;
            inst fn TryDequeue(obj: __il::ByRefMut<T>) -> bool;
            inst fn _ctor(capacity: i32) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_Count() -> i32;
            inst fn get_Item(index: i64) -> T;
            inst fn set_Item(index: i64, value: T);
        }
    }
}
