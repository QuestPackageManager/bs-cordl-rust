use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ListViewDragger")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ListViewDragger", feature = "UnityEngine+UIElements+ListViewDragger")]
    class ListViewDragger: crate::UnityEngine::UIElements::DragEventsProcessor {
        fields {
            pub m_LastDragPosition: crate::UnityEngine::UIElements::ListViewDragger_DragPosition,
            pub m_DragHoverBar: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_DragHoverItemMarker: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_DragHoverSiblingMarker: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_LeftIndentation: f32,
            pub m_SiblingBottom: f32,
            pub m_Enabled: bool,
            pub _dragAndDropController_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::ICollectionDragAndDropController>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+ListViewDragger+DragPosition")]
            pub DragPosition = crate::UnityEngine::UIElements::ListViewDragger_DragPosition;
        }
        methods {
            inst fn ApplyDragAndDropUI(dragPosition: crate::UnityEngine::UIElements::ListViewDragger_DragPosition);
            virtual(6) fn CanStartDrag(pointerPosition: crate::UnityEngine::Vector3, modifiers: crate::UnityEngine::EventModifiers) -> bool;
            virtual(10) fn ClearDragAndDropUI(dragCancelled: bool);
            inst fn GetHoverBarTopPosition(item: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>) -> f32;
            inst fn GetPreviousAndNextItemsIgnoringDraggedItems(insertAtIndex: i32, previousItemId: __il::ByRefMut<i32>, nextItemId: __il::ByRefMut<i32>);
            inst fn GetRecycledItem(pointerPosition: crate::UnityEngine::Vector3) -> __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>;
            inst fn GetVisualMode(pointerPosition: crate::UnityEngine::Vector3, modifiers: crate::UnityEngine::EventModifiers, dragPosition: __il::ByRefMut<crate::UnityEngine::UIElements::ListViewDragger_DragPosition>) -> crate::UnityEngine::UIElements::DragVisualMode;
            inst fn HandleAutoExpansion(pointerPosition: crate::UnityEngine::Vector2);
            inst fn HandleDragAndScroll(pointerPosition: crate::UnityEngine::Vector2);
            inst fn HandleSiblingInsertionAtAvailableDepthsAndChangeTargetIfNeeded(dragPosition: __il::ByRefMut<crate::UnityEngine::UIElements::ListViewDragger_DragPosition>, pointerPosition: crate::UnityEngine::Vector2);
            inst fn HandleTreePosition(pointerPosition: crate::UnityEngine::Vector2, dragPosition: __il::ByRefMut<crate::UnityEngine::UIElements::ListViewDragger_DragPosition>);
            inst fn IsDraggingDisabled() -> bool;
            inst fn MakeDragAndDropArgs(dragPosition: crate::UnityEngine::UIElements::ListViewDragger_DragPosition, modifiers: crate::UnityEngine::EventModifiers) -> crate::UnityEngine::UIElements::DragAndDropArgs;
            ctor fn New(listView: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>);
            virtual(9) fn OnDrop(pointerPosition: crate::UnityEngine::Vector3, modifiers: crate::UnityEngine::EventModifiers);
            inst fn PlaceHoverBarAt(top: f32, indentationPadding: f32, siblingBottom: f32);
            inst fn PlaceHoverBarAtElement(item: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>);
            virtual(7) fn StartDrag(pointerPosition: crate::UnityEngine::Vector3, modifiers: crate::UnityEngine::EventModifiers) -> crate::UnityEngine::UIElements::StartDragArgs;
            virtual(11) fn TryGetDragPosition(pointerPosition: crate::UnityEngine::Vector2, dragPosition: __il::ByRefMut<crate::UnityEngine::UIElements::ListViewDragger_DragPosition>) -> bool;
            virtual(8) fn UpdateDrag(pointerPosition: crate::UnityEngine::Vector3, modifiers: crate::UnityEngine::EventModifiers);
            inst fn _ApplyDragAndDropUI_g__GeometryChangedCallback_31_0(e: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>) = "<ApplyDragAndDropUI>g__GeometryChangedCallback|31_0";
            inst fn _ctor(listView: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>) = ".ctor";
            inst fn get_dragAndDropController() -> __il::Gc<crate::UnityEngine::UIElements::ICollectionDragAndDropController>;
            inst fn get_enabled() -> bool;
            inst fn get_targetScrollView() -> __il::Gc<crate::UnityEngine::UIElements::ScrollView>;
            inst fn get_targetView() -> __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>;
            inst fn set_dragAndDropController(value: __il::Gc<crate::UnityEngine::UIElements::ICollectionDragAndDropController>);
            inst fn set_enabled(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ListViewDragger+DragPosition")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ListViewDragger/DragPosition", feature = "UnityEngine+UIElements+ListViewDragger+DragPosition")]
    struct ListViewDragger_DragPosition {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::ListViewDragger_DragPosition>,
        }
        fields {
            pub insertAtIndex: i32,
            pub parentId: i32,
            pub childIndex: i32,
            pub recycledItem: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>,
            pub dropPosition: crate::UnityEngine::UIElements::DragAndDropPosition,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_ListViewDragger_DragPosition0(other: crate::UnityEngine::UIElements::ListViewDragger_DragPosition) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
        }
    }
}
