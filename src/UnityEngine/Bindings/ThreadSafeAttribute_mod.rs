use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bindings+ThreadSafeAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "ThreadSafeAttribute", feature = "UnityEngine+Bindings+ThreadSafeAttribute")]
    class ThreadSafeAttribute: crate::UnityEngine::Bindings::NativeMethodAttribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
