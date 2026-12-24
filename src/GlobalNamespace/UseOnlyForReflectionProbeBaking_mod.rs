use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UseOnlyForReflectionProbeBaking")]
cordl_type! {
    #[il2cpp("", "UseOnlyForReflectionProbeBaking", feature = "UseOnlyForReflectionProbeBaking")]
    class UseOnlyForReflectionProbeBaking: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
