use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+DelayedAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine", "DelayedAttribute", feature = "UnityEngine+DelayedAttribute")]
    class DelayedAttribute: crate::UnityEngine::PropertyAttribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
