use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+GlobalLinkedListNodeCache_1")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "GlobalLinkedListNodeCache`1", feature = "UnityEngine+ResourceManagement+Util+GlobalLinkedListNodeCache_1")]
    class GlobalLinkedListNodeCache_1<T>: __il::Il2CppObject {
        methods {
            static fn Acquire(val: T) -> __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>;
            static fn Release(node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<T>>);
            static fn SetCacheSize(length: i32);
            static fn get_CacheExists() -> bool;
        }
    }
}
