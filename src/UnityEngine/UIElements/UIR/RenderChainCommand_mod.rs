use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderChainCommand")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderChainCommand", feature = "UnityEngine+UIElements+UIR+RenderChainCommand")]
    class RenderChainCommand: crate::UnityEngine::UIElements::UIR::LinkedPoolItem_1<__il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>> {
        fields {
            pub owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub prev: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>,
            pub next: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>,
            pub isTail: bool,
            pub _cordl_type: crate::UnityEngine::UIElements::UIR::CommandType,
            pub state: crate::UnityEngine::UIElements::UIR::State,
            pub mesh: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>,
            pub indexOffset: i32,
            pub indexCount: i32,
            pub callback: __il::Gc<crate::System::Action>,
        }
        methods {
            inst fn Blit(source: __il::Gc<crate::UnityEngine::Texture>, destination: __il::Gc<crate::UnityEngine::RenderTexture>, depth: f32);
            static fn CombineScissorRects(r0: crate::UnityEngine::Rect, r1: crate::UnityEngine::Rect) -> crate::UnityEngine::Rect;
            inst fn ExecuteNonDrawMesh(drawParams: __il::Gc<crate::UnityEngine::UIElements::UIR::DrawParams>, pixelsPerPoint: f32, immediateException: __il::ByRefMut<__il::Gc<crate::System::Exception>>);
            ctor fn New();
            static fn RectPointsToPixelsAndFlipYAxis(rect: crate::UnityEngine::Rect, pixelsPerPoint: f32) -> crate::UnityEngine::RectInt;
            inst fn Reset();
            inst fn _ctor() = ".ctor";
        }
    }
}
