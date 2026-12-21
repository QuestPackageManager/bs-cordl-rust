use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TwoPaneSplitView")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TwoPaneSplitView", feature = "UnityEngine+UIElements+TwoPaneSplitView")]
    class TwoPaneSplitView: crate::UnityEngine::UIElements::VisualElement {
        fields {
            pub m_LeftPane: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_RightPane: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_FixedPane: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_FlexedPane: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_FixedPaneDimension: f32,
            pub m_DragLine: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_DragLineAnchor: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_CollapseMode: bool,
            pub m_PendingCollapseToExecute: bool,
            pub m_CollapsedChildIndex: i32,
            pub m_Content: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_Orientation: crate::UnityEngine::UIElements::TwoPaneSplitViewOrientation,
            pub m_FixedPaneIndex: i32,
            pub m_FixedPaneInitialDimension: f32,
            pub m_Resizer: __il::Gc<crate::UnityEngine::UIElements::TwoPaneSplitViewResizer>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+TwoPaneSplitView+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::TwoPaneSplitView_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+TwoPaneSplitView+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::TwoPaneSplitView_UxmlTraits;
        }
        methods {
            inst fn CollapseChild(index: i32);
            inst fn IdentifyLeftAndRightPane();
            virtual(136) fn Init(fixedPaneIndex: i32, fixedPaneInitialDimension: f32, orientation: crate::UnityEngine::UIElements::TwoPaneSplitViewOrientation);
            ctor fn New();
            inst fn OnPostDisplaySetup(evt: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            inst fn OnSizeChange(evt: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            virtual(132) fn OnViewDataReady();
            inst fn PostDisplaySetup();
            inst fn ReplacePanesBasedOnAnchor();
            inst fn SetDragLineOffset(offset: f32);
            inst fn SetFixedPaneDimension(dimension: f32);
            inst fn SetupSplitView();
            inst fn UpdateLayout(updateFixedPane: bool, updateDragLine: bool);
            inst fn _ctor() = ".ctor";
            virtual(135) fn get_contentContainer() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_dragLine() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_fixedPane() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_fixedPaneDimension() -> f32;
            inst fn get_fixedPaneIndex() -> i32;
            inst fn get_fixedPaneInitialDimension() -> f32;
            inst fn get_flexedPane() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_orientation() -> crate::UnityEngine::UIElements::TwoPaneSplitViewOrientation;
            inst fn set_fixedPaneDimension(value: f32);
            inst fn set_fixedPaneIndex(value: i32);
            inst fn set_fixedPaneInitialDimension(value: f32);
            inst fn set_orientation(value: crate::UnityEngine::UIElements::TwoPaneSplitViewOrientation);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TwoPaneSplitView+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TwoPaneSplitView/UxmlFactory", feature = "UnityEngine+UIElements+TwoPaneSplitView+UxmlFactory")]
    class TwoPaneSplitView_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::TwoPaneSplitView>, __il::Gc<crate::UnityEngine::UIElements::TwoPaneSplitView_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TwoPaneSplitView+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TwoPaneSplitView/UxmlTraits", feature = "UnityEngine+UIElements+TwoPaneSplitView+UxmlTraits")]
    class TwoPaneSplitView_UxmlTraits: crate::UnityEngine::UIElements::VisualElement_UxmlTraits {
        fields {
            pub m_FixedPaneIndex: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
            pub m_FixedPaneInitialDimension: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
            pub m_Orientation: __il::Gc<crate::UnityEngine::UIElements::UxmlEnumAttributeDescription_1<crate::UnityEngine::UIElements::TwoPaneSplitViewOrientation>>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
