use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ListViewDraggerAnimated")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ListViewDraggerAnimated", feature = "UnityEngine+UIElements+ListViewDraggerAnimated")]
    class ListViewDraggerAnimated: crate::UnityEngine::UIElements::ListViewDragger {
        fields {
            pub m_DragStartIndex: i32,
            pub m_CurrentIndex: i32,
            pub m_SelectionHeight: f32,
            pub m_LocalOffsetOnStart: f32,
            pub m_CurrentPointerPosition: crate::UnityEngine::Vector3,
            pub m_Item: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>,
            pub m_OffsetItem: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>,
            pub _isDragging_k__BackingField: bool,
        }
        methods {
            inst fn Animate(element: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>, paddingTop: f32);
            virtual(10) fn ClearDragAndDropUI(dragCancelled: bool);
            ctor fn New(listView: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>);
            virtual(9) fn OnDrop(pointerPosition: crate::UnityEngine::Vector3, modifiers: crate::UnityEngine::EventModifiers);
            virtual(7) fn StartDrag(pointerPosition: crate::UnityEngine::Vector3, modifiers: crate::UnityEngine::EventModifiers) -> crate::UnityEngine::UIElements::StartDragArgs;
            virtual(11) fn TryGetDragPosition(pointerPosition: crate::UnityEngine::Vector2, dragPosition: __il::ByRefMut<crate::UnityEngine::UIElements::ListViewDragger_DragPosition>) -> bool;
            virtual(8) fn UpdateDrag(pointerPosition: crate::UnityEngine::Vector3, modifiers: crate::UnityEngine::EventModifiers);
            inst fn _ctor(listView: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>) = ".ctor";
            inst fn get_draggedItem() -> __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>;
            inst fn get_isDragging() -> bool;
            virtual(4) fn get_supportsDragEvents() -> bool;
            inst fn set_isDragging(value: bool);
        }
    }
}
