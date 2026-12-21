use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RangeAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine", "RangeAttribute", feature = "UnityEngine+RangeAttribute")]
    class RangeAttribute: crate::UnityEngine::PropertyAttribute {
        fields {
            pub min: f32,
            pub max: f32,
        }
        methods {
            ctor fn New(min: f32, max: f32);
            inst fn _ctor(min: f32, max: f32) = ".ctor";
        }
    }
}
