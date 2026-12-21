use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+DoNotNormalizeAttribute")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "DoNotNormalizeAttribute", feature = "Unity+Mathematics+DoNotNormalizeAttribute")]
    class DoNotNormalizeAttribute: crate::UnityEngine::PropertyAttribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
