use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TransformLayouter")]
cordl_type! {
    #[il2cpp("", "TransformLayouter", feature = "TransformLayouter")]
    class TransformLayouter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
