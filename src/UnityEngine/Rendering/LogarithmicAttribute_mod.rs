use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LogarithmicAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LogarithmicAttribute", feature = "UnityEngine+Rendering+LogarithmicAttribute")]
    class LogarithmicAttribute: crate::UnityEngine::PropertyAttribute {
        fields {
            pub min: i32,
            pub max: i32,
        }
        methods {
            ctor fn New(min: i32, max: i32);
            inst fn _ctor(min: i32, max: i32) = ".ctor";
        }
    }
}
