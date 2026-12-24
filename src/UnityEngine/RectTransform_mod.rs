use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RectTransform")]
cordl_type! {
    #[il2cpp("UnityEngine", "RectTransform", feature = "UnityEngine+RectTransform")]
    class RectTransform: crate::UnityEngine::Transform, marker = UnityObject {
        types {
            #[cfg(feature = "UnityEngine+RectTransform+Axis")]
            pub Axis = crate::UnityEngine::RectTransform_Axis;
            #[cfg(feature = "UnityEngine+RectTransform+Edge")]
            pub Edge = crate::UnityEngine::RectTransform_Edge;
            #[cfg(feature = "UnityEngine+RectTransform+ReapplyDrivenProperties")]
            pub ReapplyDrivenProperties = crate::UnityEngine::RectTransform_ReapplyDrivenProperties;
        }
        methods {
            inst fn ForceUpdateRectTransforms();
            static fn ForceUpdateRectTransforms_Injected(_unity_self: crate::System::IntPtr);
            inst fn GetLocalCorners(fourCornersArray: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>);
            inst fn GetParentSize() -> crate::UnityEngine::Vector2;
            inst fn GetRectInParentSpace() -> crate::UnityEngine::Rect;
            inst fn GetWorldCorners(fourCornersArray: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>);
            ctor fn New();
            static fn SendReapplyDrivenProperties(driven: __il::Gc<crate::UnityEngine::RectTransform>);
            inst fn SetInsetAndSizeFromParentEdge(edge: crate::UnityEngine::RectTransform_Edge, inset: f32, _cordl_size: f32);
            inst fn SetSizeWithCurrentAnchors(axis: crate::UnityEngine::RectTransform_Axis, _cordl_size: f32);
            inst fn _ctor() = ".ctor";
            static fn add_reapplyDrivenProperties(value: __il::Gc<crate::UnityEngine::RectTransform_ReapplyDrivenProperties>);
            inst fn get_anchorMax() -> crate::UnityEngine::Vector2;
            static fn get_anchorMax_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            inst fn get_anchorMin() -> crate::UnityEngine::Vector2;
            static fn get_anchorMin_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            inst fn get_anchoredPosition() -> crate::UnityEngine::Vector2;
            inst fn get_anchoredPosition3D() -> crate::UnityEngine::Vector3;
            static fn get_anchoredPosition_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            inst fn get_drivenByObject() -> __il::Gc<crate::UnityEngine::Object>;
            static fn get_drivenByObject_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_drivenProperties() -> crate::UnityEngine::DrivenTransformProperties;
            static fn get_drivenProperties_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::DrivenTransformProperties;
            inst fn get_offsetMax() -> crate::UnityEngine::Vector2;
            inst fn get_offsetMin() -> crate::UnityEngine::Vector2;
            inst fn get_pivot() -> crate::UnityEngine::Vector2;
            static fn get_pivot_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            inst fn get_rect() -> crate::UnityEngine::Rect;
            static fn get_rect_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Rect>);
            inst fn get_sendChildDimensionsChange() -> bool;
            static fn get_sendChildDimensionsChange_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_sizeDelta() -> crate::UnityEngine::Vector2;
            static fn get_sizeDelta_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            static fn remove_reapplyDrivenProperties(value: __il::Gc<crate::UnityEngine::RectTransform_ReapplyDrivenProperties>);
            inst fn set_anchorMax(value: crate::UnityEngine::Vector2);
            static fn set_anchorMax_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector2>);
            inst fn set_anchorMin(value: crate::UnityEngine::Vector2);
            static fn set_anchorMin_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector2>);
            inst fn set_anchoredPosition(value: crate::UnityEngine::Vector2);
            inst fn set_anchoredPosition3D(value: crate::UnityEngine::Vector3);
            static fn set_anchoredPosition_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector2>);
            inst fn set_drivenByObject(value: __il::Gc<crate::UnityEngine::Object>);
            static fn set_drivenByObject_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_drivenProperties(value: crate::UnityEngine::DrivenTransformProperties);
            static fn set_drivenProperties_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::DrivenTransformProperties);
            inst fn set_offsetMax(value: crate::UnityEngine::Vector2);
            inst fn set_offsetMin(value: crate::UnityEngine::Vector2);
            inst fn set_pivot(value: crate::UnityEngine::Vector2);
            static fn set_pivot_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector2>);
            inst fn set_sendChildDimensionsChange(value: bool);
            static fn set_sendChildDimensionsChange_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_sizeDelta(value: crate::UnityEngine::Vector2);
            static fn set_sizeDelta_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector2>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+RectTransform+Axis")]
cordl_type! {
    #[il2cpp("UnityEngine", "RectTransform/Axis")]
    enum RectTransform_Axis: i32 {
        Horizontal = 0i32,
        Vertical = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+RectTransform+Edge")]
cordl_type! {
    #[il2cpp("UnityEngine", "RectTransform/Edge")]
    enum RectTransform_Edge: i32 {
        Bottom = 3i32,
        Left = 0i32,
        Right = 1i32,
        Top = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+RectTransform+ReapplyDrivenProperties")]
cordl_type! {
    #[il2cpp("UnityEngine", "RectTransform/ReapplyDrivenProperties", feature = "UnityEngine+RectTransform+ReapplyDrivenProperties")]
    class RectTransform_ReapplyDrivenProperties: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(driven: __il::Gc<crate::UnityEngine::RectTransform>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
