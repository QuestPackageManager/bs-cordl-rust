use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StaticBatchedMeshContainer")]
cordl_type! {
    #[il2cpp("", "StaticBatchedMeshContainer", feature = "StaticBatchedMeshContainer")]
    class StaticBatchedMeshContainer: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
