use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GroundShadow")]
cordl_type! {
    #[il2cpp("", "GroundShadow", feature = "GroundShadow")]
    class GroundShadow: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn OnEnable();
            inst fn OnValidate();
            inst fn Setup();
            inst fn _ctor() = ".ctor";
        }
    }
}
