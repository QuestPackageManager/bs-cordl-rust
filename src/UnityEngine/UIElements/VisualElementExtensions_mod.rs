use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElementExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElementExtensions", feature = "UnityEngine+UIElements+VisualElementExtensions")]
    class VisualElementExtensions: __il::Il2CppObject {
        methods {
            static fn AddManipulator(ele: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, manipulator: __il::Gc<crate::UnityEngine::UIElements::IManipulator>);
            static fn ChangeCoordinatesTo_2D(src: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, dest: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, point: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            static fn ChangeCoordinatesTo_3D(src: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, dest: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, point: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            static fn ChangeCoordinatesTo_Ray2(src: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, dest: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, ray: crate::UnityEngine::Ray) -> crate::UnityEngine::Ray = "ChangeCoordinatesTo";
            static fn ChangeCoordinatesTo_Rect1(src: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, dest: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, rect: crate::UnityEngine::Rect) -> crate::UnityEngine::Rect = "ChangeCoordinatesTo";
            static fn ChangeCoordinatesTo_Vector2_0(src: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, dest: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, point: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2 = "ChangeCoordinatesTo";
            static fn IntersectLocalRay(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, localRay: crate::UnityEngine::Ray, localPoint: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            static fn IntersectWorldRay(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, worldRay: crate::UnityEngine::Ray, distance: __il::ByRefMut<f32>, localPoint: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            static fn LocalToWorld_Ray1(ele: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, r: crate::UnityEngine::Ray) -> crate::UnityEngine::Ray = "LocalToWorld";
            static fn LocalToWorld_Vector2_0(ele: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, p: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2 = "LocalToWorld";
            static fn RemoveManipulator(ele: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, manipulator: __il::Gc<crate::UnityEngine::UIElements::IManipulator>);
            static fn StretchToParentSize(elem: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            static fn TransformRay(m: crate::UnityEngine::Matrix4x4, ray: crate::UnityEngine::Ray) -> crate::UnityEngine::Ray;
            static fn WorldToLocal3D(ele: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, p: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            static fn WorldToLocal_Ray2(ele: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, r: crate::UnityEngine::Ray) -> crate::UnityEngine::Ray = "WorldToLocal";
            static fn WorldToLocal_Rect1(ele: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, r: crate::UnityEngine::Rect) -> crate::UnityEngine::Rect = "WorldToLocal";
            static fn WorldToLocal_Vector2_0(ele: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, p: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2 = "WorldToLocal";
        }
    }
}
