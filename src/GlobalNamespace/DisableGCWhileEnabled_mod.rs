use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DisableGCWhileEnabled")]
cordl_type! {
    #[il2cpp("", "DisableGCWhileEnabled", feature = "DisableGCWhileEnabled")]
    class DisableGCWhileEnabled: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn _ctor() = ".ctor";
        }
    }
}
