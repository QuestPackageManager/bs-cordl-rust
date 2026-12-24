use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PSSortingLayer")]
cordl_type! {
    #[il2cpp("", "PSSortingLayer", feature = "PSSortingLayer")]
    class PSSortingLayer: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
