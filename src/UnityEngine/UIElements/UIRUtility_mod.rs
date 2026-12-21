use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIRUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UIRUtility", feature = "UnityEngine+UIElements+UIRUtility")]
    class UIRUtility: __il::Il2CppObject {
        methods {
            static fn CastToRect(rect: crate::UnityEngine::RectInt) -> crate::UnityEngine::Rect;
            static fn CastToRectInt(rect: crate::UnityEngine::Rect) -> crate::UnityEngine::RectInt;
            static fn ComputeMatrixRelativeToAncestor(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, ancestor: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, transform: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            static fn ComputeMatrixRelativeToRenderTree(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, transform: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            static fn ComputeTransformMatrix(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, ancestor: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, result: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            static fn Destroy(obj: __il::Gc<crate::UnityEngine::Object>);
            static fn Encapsulate(a: crate::UnityEngine::Rect, b: crate::UnityEngine::Rect) -> crate::UnityEngine::Rect;
            static fn GetNextPow2(n: i32) -> i32;
            static fn GetNextPow2Exp(n: i32) -> i32;
            static fn GetPrevPow2(n: i32) -> i32;
            static fn GetThreadIndex() -> i32;
            static fn GetVerticesTransformInfo(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, transform: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            static fn InflateByMargins(r: crate::UnityEngine::Rect, margins: crate::UnityEngine::UIElements::PostProcessingMargins) -> crate::UnityEngine::Rect;
            static fn IsRoundRect(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            static fn IsVectorImageBackground(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            static fn RectHasArea_Rect0(rect: crate::UnityEngine::Rect) -> bool = "RectHasArea";
            static fn RectHasArea_RectInt1(rect: crate::UnityEngine::RectInt) -> bool = "RectHasArea";
            static fn ShapeWindingIsClockwise(maskDepth: i32, stencilRef: i32) -> bool;
        }
    }
}
