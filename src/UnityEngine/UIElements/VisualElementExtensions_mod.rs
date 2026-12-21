use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElementExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElementExtensions", feature = "UnityEngine+UIElements+VisualElementExtensions")]
    class VisualElementExtensions: __il::Il2CppObject {
        methods {
            static fn AddManipulator(ele: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, manipulator: __il::Gc<crate::UnityEngine::UIElements::IManipulator>);
            static fn ChangeCoordinatesTo(src: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, dest: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, point: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            static fn LocalToWorld(ele: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, p: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            static fn RemoveManipulator(ele: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, manipulator: __il::Gc<crate::UnityEngine::UIElements::IManipulator>);
            static fn StretchToParentSize(elem: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            static fn WorldToLocal_Rect1(ele: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, r: crate::UnityEngine::Rect) -> crate::UnityEngine::Rect = "WorldToLocal";
            static fn WorldToLocal_Vector2_0(ele: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, p: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2 = "WorldToLocal";
        }
    }
}
