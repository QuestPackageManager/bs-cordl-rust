use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TwoPaneSplitViewResizer")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TwoPaneSplitViewResizer", feature = "UnityEngine+UIElements+TwoPaneSplitViewResizer")]
    class TwoPaneSplitViewResizer: crate::UnityEngine::UIElements::PointerManipulator, fields_at = 0x24 {
        fields {
            pub m_Start: crate::UnityEngine::Vector3,
            pub m_Active: bool,
            pub m_SplitView: __il::Gc<crate::UnityEngine::UIElements::TwoPaneSplitView>,
            pub m_Direction: i32,
            pub m_Delta: f32,
        }
        methods {
            inst fn ApplyDelta(delta: f32);
            inst fn InterruptPointerMove(e: __il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>);
            ctor fn New(splitView: __il::Gc<crate::UnityEngine::UIElements::TwoPaneSplitView>, dir: i32);
            inst fn OnPointerDown(e: __il::Gc<crate::UnityEngine::UIElements::PointerDownEvent>);
            inst fn OnPointerMove(e: __il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>);
            inst fn OnPointerUp(e: __il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>);
            virtual(5) fn RegisterCallbacksOnTarget();
            virtual(6) fn UnregisterCallbacksFromTarget();
            inst fn _ctor(splitView: __il::Gc<crate::UnityEngine::UIElements::TwoPaneSplitView>, dir: i32) = ".ctor";
            inst fn get_fixedPane() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_fixedPaneMargins() -> f32;
            inst fn get_fixedPaneMinDimension() -> f32;
            inst fn get_flexedPane() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_flexedPaneMargin() -> f32;
            inst fn get_flexedPaneMinDimension() -> f32;
            inst fn get_orientation() -> crate::UnityEngine::UIElements::TwoPaneSplitViewOrientation;
        }
    }
}
