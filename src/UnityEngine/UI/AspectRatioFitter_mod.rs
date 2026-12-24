use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+AspectRatioFitter")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "AspectRatioFitter", feature = "UnityEngine+UI+AspectRatioFitter")]
    class AspectRatioFitter: crate::UnityEngine::EventSystems::UIBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::UI::ILayoutController,
            crate::UnityEngine::UI::ILayoutSelfController,
        }
        fields {
            pub m_AspectMode: crate::UnityEngine::UI::AspectRatioFitter_AspectMode,
            pub m_AspectRatio: f32,
            pub m_Rect: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_DelayedSetDirty: bool,
            pub m_DoesParentExist: bool,
            pub m_Tracker: crate::UnityEngine::DrivenRectTransformTracker,
        }
        types {
            #[cfg(feature = "UnityEngine+UI+AspectRatioFitter+AspectMode")]
            pub AspectMode = crate::UnityEngine::UI::AspectRatioFitter_AspectMode;
        }
        methods {
            inst fn DoesParentExists() -> bool;
            inst fn GetParentSize() -> crate::UnityEngine::Vector2;
            inst fn GetSizeDeltaToProduceSize(_cordl_size: f32, axis: i32) -> f32;
            inst fn IsAspectModeValid() -> bool;
            inst fn IsComponentValidOnObject() -> bool;
            ctor fn New();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            virtual(10) fn OnRectTransformDimensionsChange();
            virtual(12) fn OnTransformParentChanged();
            inst fn SetDirty();
            virtual(20) fn SetLayoutHorizontal();
            virtual(21) fn SetLayoutVertical();
            virtual(6) fn Start();
            virtual(19) fn Update();
            inst fn UpdateRect();
            inst fn _ctor() = ".ctor";
            inst fn get_aspectMode() -> crate::UnityEngine::UI::AspectRatioFitter_AspectMode;
            inst fn get_aspectRatio() -> f32;
            inst fn get_rectTransform() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn set_aspectMode(value: crate::UnityEngine::UI::AspectRatioFitter_AspectMode);
            inst fn set_aspectRatio(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+AspectRatioFitter+AspectMode")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "AspectRatioFitter/AspectMode")]
    enum AspectRatioFitter_AspectMode: i32 {
        EnvelopeParent = 4i32,
        FitInParent = 3i32,
        HeightControlsWidth = 2i32,
        None = 0i32,
        WidthControlsHeight = 1i32,
    }
}
