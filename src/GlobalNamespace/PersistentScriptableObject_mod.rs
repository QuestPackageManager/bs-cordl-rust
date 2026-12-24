use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PersistentScriptableObject")]
cordl_type! {
    #[il2cpp("", "PersistentScriptableObject", feature = "PersistentScriptableObject")]
    class PersistentScriptableObject: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        methods {
            ctor fn New();
            virtual(4) fn OnEnable();
            inst fn _ctor() = ".ctor";
        }
    }
}
