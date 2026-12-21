use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderChainCommand")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderChainCommand", feature = "UnityEngine+UIElements+UIR+RenderChainCommand")]
    class RenderChainCommand: crate::UnityEngine::UIElements::UIR::LinkedPoolItem_1<__il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>> {
        fields {
            pub owner: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
            pub prev: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>,
            pub next: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>,
            pub _cordl_type: crate::UnityEngine::UIElements::UIR::CommandType,
            pub flags: crate::UnityEngine::UIElements::UIR::CommandFlags,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub userProps: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
            pub texture: crate::UnityEngine::UIElements::TextureId,
            pub stencilRef: i32,
            pub sdfScale: f32,
            pub sharpness: f32,
            pub mesh: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>,
            pub indexOffset: i32,
            pub indexCount: i32,
            pub callback: __il::Gc<crate::System::Action>,
        }
        methods {
            static fn CombineScissorRects(r0: crate::UnityEngine::Rect, r1: crate::UnityEngine::Rect) -> crate::UnityEngine::Rect;
            inst fn ExecuteNonDrawMesh(drawParams: __il::Gc<crate::UnityEngine::UIElements::UIR::DrawParams>, pixelsPerPoint: f32, immediateException: __il::ByRefMut<__il::Gc<crate::System::Exception>>);
            ctor fn New();
            static fn PopScissor(drawParams: __il::Gc<crate::UnityEngine::UIElements::UIR::DrawParams>, pixelsPerPoint: f32);
            static fn PushScissor(drawParams: __il::Gc<crate::UnityEngine::UIElements::UIR::DrawParams>, scissor: crate::UnityEngine::Rect, pixelsPerPoint: f32);
            static fn RectPointsToPixelsAndFlipYAxis(rect: crate::UnityEngine::Rect, boundsMin: crate::UnityEngine::Vector2, pixelsPerPoint: f32) -> crate::UnityEngine::RectInt;
            inst fn Reset();
            inst fn _ctor() = ".ctor";
        }
    }
}
