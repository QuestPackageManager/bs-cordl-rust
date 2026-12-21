use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+FrameRateFieldAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "FrameRateFieldAttribute", feature = "UnityEngine+Timeline+FrameRateFieldAttribute")]
    class FrameRateFieldAttribute: crate::UnityEngine::PropertyAttribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
