use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+PooledResourceEntry_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "PooledResourceEntry`1", feature = "UnityEngine+Rendering+RenderGraphModule+PooledResourceEntry_1")]
    struct PooledResourceEntry_1<Type> {
        fields {
            pub resource: Type,
            pub frameIndex: i32,
            pub executionCount: i32,
        }
        methods {
            inst fn _ctor(resource: Type, frameIndex: i32, executionCount: i32) = ".ctor";
        }
    }
}
