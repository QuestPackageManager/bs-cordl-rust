use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BakeIdMapper")]
cordl_type! {
    #[il2cpp("", "BakeIdMapper", feature = "BakeIdMapper")]
    class BakeIdMapper: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
