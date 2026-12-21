use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIRUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UIRUtility", feature = "UnityEngine+UIElements+UIRUtility")]
    class UIRUtility: __il::Il2CppObject {
        methods {
            static fn ComputeTransformMatrix(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, ancestor: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, result: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            static fn Destroy(obj: __il::Gc<crate::UnityEngine::Object>);
            static fn GetNextPow2(n: i32) -> i32;
            static fn GetNextPow2Exp(n: i32) -> i32;
            static fn GetPrevPow2(n: i32) -> i32;
            static fn GetThreadIndex() -> i32;
            static fn GetVerticesTransformInfo(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, transform: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            static fn IsRoundRect(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            static fn IsVectorImageBackground(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            static fn ShapeWindingIsClockwise(maskDepth: i32, stencilRef: i32) -> bool;
        }
    }
}
