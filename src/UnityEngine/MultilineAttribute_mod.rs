use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+MultilineAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine", "MultilineAttribute", feature = "UnityEngine+MultilineAttribute")]
    class MultilineAttribute: crate::UnityEngine::PropertyAttribute {
        fields {
            pub lines: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
