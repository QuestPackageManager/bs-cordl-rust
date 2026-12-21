use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Scripting+GarbageCollector")]
cordl_type! {
    #[il2cpp("UnityEngine.Scripting", "GarbageCollector", feature = "UnityEngine+Scripting+GarbageCollector")]
    class GarbageCollector: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Scripting+GarbageCollector+Mode")]
            pub Mode = crate::UnityEngine::Scripting::GarbageCollector_Mode;
        }
        methods {
            static fn GetMode() -> crate::UnityEngine::Scripting::GarbageCollector_Mode;
            static fn SetMode(mode: crate::UnityEngine::Scripting::GarbageCollector_Mode);
            static fn get_GCMode() -> crate::UnityEngine::Scripting::GarbageCollector_Mode;
            static fn set_GCMode(value: crate::UnityEngine::Scripting::GarbageCollector_Mode);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Scripting+GarbageCollector+Mode")]
cordl_type! {
    #[il2cpp("UnityEngine.Scripting", "GarbageCollector/Mode")]
    enum GarbageCollector_Mode: i32 {
        Disabled = 0i32,
        Enabled = 1i32,
        Manual = 2i32,
    }
}
