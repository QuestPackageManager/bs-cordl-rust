use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeRingQueueDebugView_1")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeRingQueueDebugView`1", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeRingQueueDebugView_1")]
    class UnsafeRingQueueDebugView_1<T>: __il::Il2CppObject {
        fields {
            pub Data: crate::Unity::Collections::LowLevel::Unsafe::UnsafeRingQueue_1<T>,
        }
        methods {
            ctor fn New(data: crate::Unity::Collections::LowLevel::Unsafe::UnsafeRingQueue_1<T>);
            inst fn _ctor(data: crate::Unity::Collections::LowLevel::Unsafe::UnsafeRingQueue_1<T>) = ".ctor";
            inst fn get_Items() -> __il::Gc<__il::Il2CppArray<T>>;
        }
    }
}
