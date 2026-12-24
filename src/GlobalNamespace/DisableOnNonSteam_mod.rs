use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DisableOnNonSteam")]
cordl_type! {
    #[il2cpp("", "DisableOnNonSteam", feature = "DisableOnNonSteam")]
    class DisableOnNonSteam: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
