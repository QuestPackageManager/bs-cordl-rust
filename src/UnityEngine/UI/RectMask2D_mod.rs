use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+RectMask2D")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "RectMask2D", feature = "UnityEngine+UI+RectMask2D")]
    class RectMask2D: crate::UnityEngine::EventSystems::UIBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::ICanvasRaycastFilter,
            crate::UnityEngine::UI::IClipper,
        }
        fields {
            pub m_VertexClipper: __il::Gc<crate::UnityEngine::UI::RectangularVertexClipper>,
            pub m_RectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_MaskableTargets: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UI::MaskableGraphic>>>,
            pub m_ClipTargets: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UI::IClippable>>>,
            pub m_ShouldRecalculateClipRects: bool,
            pub m_Clippers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UI::RectMask2D>>>,
            pub m_LastClipRectCanvasSpace: crate::UnityEngine::Rect,
            pub m_ForceClip: bool,
            pub m_Padding: crate::UnityEngine::Vector4,
            pub m_Softness: crate::UnityEngine::Vector2Int,
            pub m_Canvas: __il::Gc<crate::UnityEngine::Canvas>,
            pub m_Corners: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
        }
        methods {
            inst fn AddClippable(clippable: __il::Gc<crate::UnityEngine::UI::IClippable>);
            virtual(19) fn IsRaycastLocationValid(sp: crate::UnityEngine::Vector2, eventCamera: __il::Gc<crate::UnityEngine::Camera>) -> bool;
            ctor fn New();
            virtual(15) fn OnCanvasHierarchyChanged();
            virtual(8) fn OnDestroy();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            virtual(12) fn OnTransformParentChanged();
            virtual(20) fn PerformClipping();
            inst fn RemoveClippable(clippable: __il::Gc<crate::UnityEngine::UI::IClippable>);
            virtual(21) fn UpdateClipSoftness();
            inst fn _ctor() = ".ctor";
            inst fn get_Canvas() -> __il::Gc<crate::UnityEngine::Canvas>;
            inst fn get_canvasRect() -> crate::UnityEngine::Rect;
            inst fn get_padding() -> crate::UnityEngine::Vector4;
            inst fn get_rectTransform() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_rootCanvasRect() -> crate::UnityEngine::Rect;
            inst fn get_softness() -> crate::UnityEngine::Vector2Int;
            inst fn set_padding(value: crate::UnityEngine::Vector4);
            inst fn set_softness(value: crate::UnityEngine::Vector2Int);
        }
    }
}
