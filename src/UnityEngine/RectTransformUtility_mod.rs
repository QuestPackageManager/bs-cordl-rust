use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RectTransformUtility")]
cordl_type! {
    #[il2cpp("UnityEngine", "RectTransformUtility", feature = "UnityEngine+RectTransformUtility")]
    class RectTransformUtility: __il::Il2CppObject {
        methods {
            static fn FlipLayoutAxes(rect: __il::Gc<crate::UnityEngine::RectTransform>, keepPositioning: bool, recursive: bool);
            static fn FlipLayoutOnAxis(rect: __il::Gc<crate::UnityEngine::RectTransform>, axis: i32, keepPositioning: bool, recursive: bool);
            static fn GetTransposed(input: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            static fn PixelAdjustPoint(point: crate::UnityEngine::Vector2, elementTransform: __il::Gc<crate::UnityEngine::Transform>, canvas: __il::Gc<crate::UnityEngine::Canvas>) -> crate::UnityEngine::Vector2;
            static fn PixelAdjustPoint_Injected(point: __il::ByRef<crate::UnityEngine::Vector2>, elementTransform: crate::System::IntPtr, canvas: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            static fn PixelAdjustRect(rectTransform: __il::Gc<crate::UnityEngine::RectTransform>, canvas: __il::Gc<crate::UnityEngine::Canvas>) -> crate::UnityEngine::Rect;
            static fn PixelAdjustRect_Injected(rectTransform: crate::System::IntPtr, canvas: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Rect>);
            static fn PointInRectangle(screenPoint: crate::UnityEngine::Vector2, rect: __il::Gc<crate::UnityEngine::RectTransform>, cam: __il::Gc<crate::UnityEngine::Camera>, offset: crate::UnityEngine::Vector4) -> bool;
            static fn PointInRectangle_Injected(screenPoint: __il::ByRef<crate::UnityEngine::Vector2>, rect: crate::System::IntPtr, cam: crate::System::IntPtr, offset: __il::ByRef<crate::UnityEngine::Vector4>) -> bool;
            static fn RectangleContainsScreenPoint_RectTransform_Vector2_Camera0(rect: __il::Gc<crate::UnityEngine::RectTransform>, screenPoint: crate::UnityEngine::Vector2, cam: __il::Gc<crate::UnityEngine::Camera>) -> bool = "RectangleContainsScreenPoint";
            static fn RectangleContainsScreenPoint_Vector4_1(rect: __il::Gc<crate::UnityEngine::RectTransform>, screenPoint: crate::UnityEngine::Vector2, cam: __il::Gc<crate::UnityEngine::Camera>, offset: crate::UnityEngine::Vector4) -> bool = "RectangleContainsScreenPoint";
            static fn ScreenPointToLocalPointInRectangle(rect: __il::Gc<crate::UnityEngine::RectTransform>, screenPoint: crate::UnityEngine::Vector2, cam: __il::Gc<crate::UnityEngine::Camera>, localPoint: __il::ByRefMut<crate::UnityEngine::Vector2>) -> bool;
            static fn ScreenPointToRay(cam: __il::Gc<crate::UnityEngine::Camera>, screenPos: crate::UnityEngine::Vector2) -> crate::UnityEngine::Ray;
            static fn ScreenPointToWorldPointInRectangle(rect: __il::Gc<crate::UnityEngine::RectTransform>, screenPoint: crate::UnityEngine::Vector2, cam: __il::Gc<crate::UnityEngine::Camera>, worldPoint: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            static fn WorldToScreenPoint(cam: __il::Gc<crate::UnityEngine::Camera>, worldPoint: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector2;
        }
    }
}
