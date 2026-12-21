use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CompositeTransformTarget")]
cordl_type! {
    #[il2cpp("", "CompositeTransformTarget", feature = "CompositeTransformTarget")]
    class CompositeTransformTarget: crate::UnityEngine::MonoBehaviour {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
