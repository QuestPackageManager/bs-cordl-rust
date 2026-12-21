use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+U2D+SpriteIntermediateRendererInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.U2D", "SpriteIntermediateRendererInfo", feature = "UnityEngine+Experimental+U2D+SpriteIntermediateRendererInfo")]
    struct SpriteIntermediateRendererInfo {
        fields {
            pub SpriteID: i32,
            pub TextureID: i32,
            pub MaterialID: i32,
            pub Color: crate::UnityEngine::Color,
            pub Transform: crate::UnityEngine::Matrix4x4,
            pub Bounds: crate::UnityEngine::Bounds,
            pub Layer: i32,
            pub SortingLayer: i32,
            pub SortingOrder: i32,
            pub SceneCullingMask: u64,
            pub IndexData: crate::System::IntPtr,
            pub VertexData: crate::System::IntPtr,
            pub IndexCount: i32,
            pub VertexCount: i32,
            pub ShaderChannelMask: i32,
        }
    }
}
