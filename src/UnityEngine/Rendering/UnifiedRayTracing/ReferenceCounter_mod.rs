use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+ReferenceCounter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "ReferenceCounter", feature = "UnityEngine+Rendering+UnifiedRayTracing+ReferenceCounter")]
    class ReferenceCounter: __il::Il2CppObject {
        fields {
            pub value: u64,
        }
        methods {
            inst fn Dec();
            inst fn Inc();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
