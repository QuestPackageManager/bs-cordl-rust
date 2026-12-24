use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IListDragAndDropArgs")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IListDragAndDropArgs", feature = "UnityEngine+UIElements+IListDragAndDropArgs")]
    interface IListDragAndDropArgs, contract = IListDragAndDropArgs_Methods {
        methods {
            virtual(2) fn get_childIndex() -> i32;
            virtual(3) fn get_dragAndDropData() -> __il::Gc<crate::UnityEngine::UIElements::DragAndDropData>;
            virtual(4) fn get_dragAndDropPosition() -> crate::UnityEngine::UIElements::DragAndDropPosition;
            virtual(0) fn get_insertAtIndex() -> i32;
            virtual(1) fn get_parentId() -> i32;
        }
    }
}
