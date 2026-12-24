use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DisableOnNonOculus")]
cordl_type! {
    #[il2cpp("", "DisableOnNonOculus", feature = "DisableOnNonOculus")]
    class DisableOnNonOculus: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
