use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ScriptingRuntime")]
cordl_type! {
    #[il2cpp("UnityEngine", "ScriptingRuntime", feature = "UnityEngine+ScriptingRuntime")]
    class ScriptingRuntime: __il::Il2CppObject {
        methods {
            static fn GetAllUserAssemblies() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
        }
    }
}
