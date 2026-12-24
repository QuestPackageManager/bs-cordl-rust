use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DisableOnNonQuest")]
cordl_type! {
    #[il2cpp("", "DisableOnNonQuest", feature = "DisableOnNonQuest")]
    class DisableOnNonQuest: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
