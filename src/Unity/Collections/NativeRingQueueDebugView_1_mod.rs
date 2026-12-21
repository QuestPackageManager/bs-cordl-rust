use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeRingQueueDebugView_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeRingQueueDebugView`1", feature = "Unity+Collections+NativeRingQueueDebugView_1")]
    class NativeRingQueueDebugView_1<T>: __il::Il2CppObject {
        fields {
            pub Data: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New(data: crate::Unity::Collections::NativeRingQueue_1<T>);
            inst fn _ctor(data: crate::Unity::Collections::NativeRingQueue_1<T>) = ".ctor";
            inst fn get_Items() -> __il::Gc<__il::Il2CppArray<T>>;
        }
    }
}
