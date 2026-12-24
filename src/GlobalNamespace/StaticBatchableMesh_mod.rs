use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StaticBatchableMesh")]
cordl_type! {
    #[il2cpp("", "StaticBatchableMesh", feature = "StaticBatchableMesh")]
    class StaticBatchableMesh: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
