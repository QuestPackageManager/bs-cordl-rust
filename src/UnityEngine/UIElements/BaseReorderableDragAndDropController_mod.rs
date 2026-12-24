use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseReorderableDragAndDropController")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseReorderableDragAndDropController", feature = "UnityEngine+UIElements+BaseReorderableDragAndDropController")]
    class BaseReorderableDragAndDropController: __il::Il2CppObject, contract = BaseReorderableDragAndDropController_Methods {
        implements {
            crate::UnityEngine::UIElements::ICollectionDragAndDropController,
            crate::UnityEngine::UIElements::IDragAndDropController_1<__il::Gc<crate::UnityEngine::UIElements::IListDragAndDropArgs>>,
            crate::UnityEngine::UIElements::IReorderable,
        }
        fields {
            pub m_View: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>,
            pub m_SortedSelectedIds: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub _enableReordering_k__BackingField: bool,
        }
        methods {
            virtual(16) fn CanDrop() -> bool;
            virtual(15) fn CanStartDrag(itemIds: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>) -> bool;
            virtual(18) fn CompareId(id1: i32, id2: i32) -> i32;
            virtual(21) fn DragCleanup();
            inst fn GetSortedSelectedIds() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>;
            virtual(22) fn HandleAutoExpand(item: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>, pointerPosition: crate::UnityEngine::Vector2);
            abstract(19) fn HandleDragAndDrop(args: __il::Gc<crate::UnityEngine::UIElements::IListDragAndDropArgs>) -> crate::UnityEngine::UIElements::DragVisualMode;
            ctor fn New(view: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>);
            virtual(20) fn OnDrop(args: __il::Gc<crate::UnityEngine::UIElements::IListDragAndDropArgs>);
            virtual(17) fn SetupDragAndDrop(itemIds: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>, skipText: bool) -> crate::UnityEngine::UIElements::StartDragArgs;
            inst fn _ctor(view: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>) = ".ctor";
            virtual(13) fn get_enableReordering() -> bool;
            virtual(14) fn set_enableReordering(value: bool);
        }
    }
}
