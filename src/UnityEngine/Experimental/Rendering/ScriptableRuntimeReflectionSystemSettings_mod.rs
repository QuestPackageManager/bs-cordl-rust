use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Experimental+Rendering+ScriptableRuntimeReflectionSystemSettings"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Rendering", "ScriptableRuntimeReflectionSystemSettings", feature = "UnityEngine+Experimental+Rendering+ScriptableRuntimeReflectionSystemSettings")]
    class ScriptableRuntimeReflectionSystemSettings: __il::Il2CppObject {
        methods {
            static fn ScriptingDirtyReflectionSystemInstance();
            static fn get_Internal_ScriptableRuntimeReflectionSystemSettings_instance() -> __il::Gc<crate::UnityEngine::Experimental::Rendering::ScriptableRuntimeReflectionSystemWrapper>;
            static fn set_Internal_ScriptableRuntimeReflectionSystemSettings_system(value: __il::Gc<crate::UnityEngine::Experimental::Rendering::IScriptableRuntimeReflectionSystem>);
        }
    }
}
