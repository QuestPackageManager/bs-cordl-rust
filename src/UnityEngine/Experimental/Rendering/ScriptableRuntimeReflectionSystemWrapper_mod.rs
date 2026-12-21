use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Experimental+Rendering+ScriptableRuntimeReflectionSystemWrapper"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Rendering", "ScriptableRuntimeReflectionSystemWrapper", feature = "UnityEngine+Experimental+Rendering+ScriptableRuntimeReflectionSystemWrapper")]
    class ScriptableRuntimeReflectionSystemWrapper: __il::Il2CppObject {
        fields {
            pub _implementation_k__BackingField: __il::Gc<crate::UnityEngine::Experimental::Rendering::IScriptableRuntimeReflectionSystem>,
        }
        methods {
            inst fn Internal_ScriptableRuntimeReflectionSystemWrapper_TickRealtimeProbes(result: __il::ByRefMut<bool>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_implementation() -> __il::Gc<crate::UnityEngine::Experimental::Rendering::IScriptableRuntimeReflectionSystem>;
            inst fn set_implementation(value: __il::Gc<crate::UnityEngine::Experimental::Rendering::IScriptableRuntimeReflectionSystem>);
        }
    }
}
