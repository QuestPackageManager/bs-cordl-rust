use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+QueryParameters")]
cordl_type! {
    #[il2cpp("UnityEngine", "QueryParameters", feature = "UnityEngine+QueryParameters")]
    struct QueryParameters {
        fields {
            pub layerMask: i32,
            pub hitMultipleFaces: bool,
            pub hitTriggers: crate::UnityEngine::QueryTriggerInteraction,
            pub hitBackfaces: bool,
        }
        methods {
            inst fn _ctor(layerMask: i32, hitMultipleFaces: bool, hitTriggers: crate::UnityEngine::QueryTriggerInteraction, hitBackfaces: bool) = ".ctor";
            static fn get_Default() -> crate::UnityEngine::QueryParameters;
        }
    }
}
