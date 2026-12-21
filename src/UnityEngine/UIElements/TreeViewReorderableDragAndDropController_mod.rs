use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TreeViewReorderableDragAndDropController")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TreeViewReorderableDragAndDropController", feature = "UnityEngine+UIElements+TreeViewReorderableDragAndDropController")]
    class TreeViewReorderableDragAndDropController: crate::UnityEngine::UIElements::BaseReorderableDragAndDropController {
        fields {
            pub m_DropData: __il::Gc<crate::UnityEngine::UIElements::TreeViewReorderableDragAndDropController_DropData>,
            pub m_TreeView: __il::Gc<crate::UnityEngine::UIElements::BaseTreeView>,
            pub m_ExpandDropItemScheduledItem: __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>,
            pub m_ExpandDropItemCallback: __il::Gc<crate::System::Action>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+TreeViewReorderableDragAndDropController+DropData")]
            pub DropData = crate::UnityEngine::UIElements::TreeViewReorderableDragAndDropController_DropData;
        }
        methods {
            virtual(16) fn CanDrop() -> bool;
            virtual(18) fn CompareId(id1: i32, id2: i32) -> i32;
            inst fn DelayExpandDropItem();
            virtual(21) fn DragCleanup();
            inst fn ExpandDropItem();
            virtual(22) fn HandleAutoExpand(item: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>, pointerPosition: crate::UnityEngine::Vector2);
            virtual(19) fn HandleDragAndDrop(args: __il::Gc<crate::UnityEngine::UIElements::IListDragAndDropArgs>) -> crate::UnityEngine::UIElements::DragVisualMode;
            ctor fn New(view: __il::Gc<crate::UnityEngine::UIElements::BaseTreeView>);
            virtual(20) fn OnDrop(args: __il::Gc<crate::UnityEngine::UIElements::IListDragAndDropArgs>);
            inst fn RestoreExpanded(ids: __il::Gc<crate::System::Collections::Generic::List_1<i32>>);
            virtual(17) fn SetupDragAndDrop(itemIds: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>, skipText: bool) -> crate::UnityEngine::UIElements::StartDragArgs;
            inst fn _ctor(view: __il::Gc<crate::UnityEngine::UIElements::BaseTreeView>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+TreeViewReorderableDragAndDropController+DropData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TreeViewReorderableDragAndDropController/DropData", feature = "UnityEngine+UIElements+TreeViewReorderableDragAndDropController+DropData")]
    class TreeViewReorderableDragAndDropController_DropData: __il::Il2CppObject {
        fields {
            pub expandedIdsBeforeDrag: __il::Gc<__il::Il2CppArray<i32>>,
            pub draggedIds: __il::Gc<__il::Il2CppArray<i32>>,
            pub lastItemId: i32,
            pub expandItemBeginTimerMs: f32,
            pub expandItemBeginPosition: crate::UnityEngine::Vector2,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
