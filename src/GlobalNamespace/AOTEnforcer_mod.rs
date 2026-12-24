use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AOTEnforcer")]
cordl_type! {
    #[il2cpp("", "AOTEnforcer", feature = "AOTEnforcer")]
    class AOTEnforcer: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
