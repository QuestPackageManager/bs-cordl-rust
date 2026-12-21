use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+MinAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine", "MinAttribute", feature = "UnityEngine+MinAttribute")]
    class MinAttribute: crate::UnityEngine::PropertyAttribute {
        fields {
            pub min: f32,
        }
        methods {
            ctor fn New(min: f32);
            inst fn _ctor(min: f32) = ".ctor";
        }
    }
}
