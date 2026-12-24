use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IgnoreForReflectionProbeBaking")]
cordl_type! {
    #[il2cpp("", "IgnoreForReflectionProbeBaking", feature = "IgnoreForReflectionProbeBaking")]
    class IgnoreForReflectionProbeBaking: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
