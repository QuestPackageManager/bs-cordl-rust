use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ReusableListViewItem")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ReusableListViewItem", feature = "UnityEngine+UIElements+ReusableListViewItem")]
    class ReusableListViewItem: crate::UnityEngine::UIElements::ReusableCollectionItem {
        fields {
            pub m_Container: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_DragHandle: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_ItemContainer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        }
        methods {
            virtual(7) fn DetachElement();
            inst fn Init(item: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, usesAnimatedDragger: bool);
            ctor fn New();
            virtual(11) fn OnGeometryChanged(evt: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            virtual(6) fn PreAttachElement();
            virtual(10) fn SetDragGhost(dragGhost: bool);
            inst fn SetDragHandleEnabled(enabled: bool);
            inst fn UpdateDragHandle(needsDragHandle: bool);
            inst fn UpdateHierarchy(root: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, item: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, usesAnimatedDragger: bool);
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_rootElement() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
        }
    }
}
