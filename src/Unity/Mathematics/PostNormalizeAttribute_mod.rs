use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+PostNormalizeAttribute")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "PostNormalizeAttribute", feature = "Unity+Mathematics+PostNormalizeAttribute")]
    class PostNormalizeAttribute: crate::UnityEngine::PropertyAttribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
