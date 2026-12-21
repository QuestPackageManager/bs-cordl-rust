use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+OccluderParameters")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OccluderParameters", feature = "UnityEngine+Rendering+OccluderParameters")]
    struct OccluderParameters {
        fields {
            pub viewInstanceID: i32,
            pub subviewCount: i32,
            pub depthTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub depthSize: crate::UnityEngine::Vector2Int,
            pub depthIsArray: bool,
        }
        methods {
            inst fn _ctor(viewInstanceID: i32) = ".ctor";
        }
    }
}
