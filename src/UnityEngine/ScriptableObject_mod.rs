use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ScriptableObject")]
cordl_type! {
    #[il2cpp("UnityEngine", "ScriptableObject", feature = "UnityEngine+ScriptableObject")]
    class ScriptableObject: crate::UnityEngine::Object, marker = UnityObject {
        methods {
            static fn CreateInstance_1<T>() -> T = "CreateInstance";
            static fn CreateInstance_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::ScriptableObject> = "CreateInstance";
            static fn CreateScriptableObject(_cordl_self: __il::Gc<crate::UnityEngine::ScriptableObject>);
            static fn CreateScriptableObjectInstanceFromType(_cordl_type: __il::Gc<crate::System::Type>, applyDefaultsAndReset: bool) -> __il::Gc<crate::UnityEngine::ScriptableObject>;
            static fn CreateScriptableObjectInstanceFromType_Injected(_cordl_type: __il::Gc<crate::System::Type>, applyDefaultsAndReset: bool) -> crate::System::IntPtr;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
