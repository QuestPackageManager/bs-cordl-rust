use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Rendering+BuiltinRuntimeReflectionSystem")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Rendering", "BuiltinRuntimeReflectionSystem", feature = "UnityEngine+Experimental+Rendering+BuiltinRuntimeReflectionSystem")]
    class BuiltinRuntimeReflectionSystem: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
            crate::UnityEngine::Experimental::Rendering::IScriptableRuntimeReflectionSystem,
        }
        methods {
            static fn BuiltinUpdate() -> bool;
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            static fn Internal_BuiltinRuntimeReflectionSystem_New() -> __il::Gc<crate::UnityEngine::Experimental::Rendering::BuiltinRuntimeReflectionSystem>;
            ctor fn New();
            inst fn TickRealtimeProbes() -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
