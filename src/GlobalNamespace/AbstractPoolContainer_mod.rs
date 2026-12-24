use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AbstractPoolContainer")]
cordl_type! {
    #[il2cpp("", "AbstractPoolContainer", feature = "AbstractPoolContainer")]
    class AbstractPoolContainer: crate::UnityEngine::MonoBehaviour, contract = AbstractPoolContainer_Methods, marker = UnityObject {
        methods {
            abstract(4) fn DespawnAll();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
