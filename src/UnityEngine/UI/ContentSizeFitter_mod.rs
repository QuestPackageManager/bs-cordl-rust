use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+ContentSizeFitter")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "ContentSizeFitter", feature = "UnityEngine+UI+ContentSizeFitter")]
    class ContentSizeFitter: crate::UnityEngine::EventSystems::UIBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::UI::ILayoutController,
            crate::UnityEngine::UI::ILayoutSelfController,
        }
        fields {
            pub m_HorizontalFit: crate::UnityEngine::UI::ContentSizeFitter_FitMode,
            pub m_VerticalFit: crate::UnityEngine::UI::ContentSizeFitter_FitMode,
            pub m_Rect: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_Tracker: crate::UnityEngine::DrivenRectTransformTracker,
        }
        types {
            #[cfg(feature = "UnityEngine+UI+ContentSizeFitter+FitMode")]
            pub FitMode = crate::UnityEngine::UI::ContentSizeFitter_FitMode;
        }
        methods {
            inst fn HandleSelfFittingAlongAxis(axis: i32);
            ctor fn New();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            virtual(10) fn OnRectTransformDimensionsChange();
            inst fn SetDirty();
            virtual(19) fn SetLayoutHorizontal();
            virtual(20) fn SetLayoutVertical();
            inst fn _ctor() = ".ctor";
            inst fn get_horizontalFit() -> crate::UnityEngine::UI::ContentSizeFitter_FitMode;
            inst fn get_rectTransform() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_verticalFit() -> crate::UnityEngine::UI::ContentSizeFitter_FitMode;
            inst fn set_horizontalFit(value: crate::UnityEngine::UI::ContentSizeFitter_FitMode);
            inst fn set_verticalFit(value: crate::UnityEngine::UI::ContentSizeFitter_FitMode);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+ContentSizeFitter+FitMode")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "ContentSizeFitter/FitMode")]
    enum ContentSizeFitter_FitMode: i32 {
        MinSize = 1i32,
        PreferredSize = 2i32,
        Unconstrained = 0i32,
    }
}
