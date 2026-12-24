use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CompositeElement")]
cordl_type! {
    #[il2cpp("", "CompositeElement", feature = "CompositeElement")]
    class CompositeElement: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
