use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ItemForFocussedScrolling")]
cordl_type! {
    #[il2cpp("HMUI", "ItemForFocussedScrolling", feature = "HMUI+ItemForFocussedScrolling")]
    class ItemForFocussedScrolling: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
