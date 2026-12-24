use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IDragAndDropController_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IDragAndDropController`1", feature = "UnityEngine+UIElements+IDragAndDropController_1")]
    interface IDragAndDropController_1<TArgs>, contract = IDragAndDropController_1_Methods {
        methods {
            virtual(0) fn CanStartDrag(itemIds: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>) -> bool;
            virtual(4) fn DragCleanup();
            virtual(6) fn GetSortedSelectedIds() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>;
            virtual(5) fn HandleAutoExpand(item: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>, pointerPosition: crate::UnityEngine::Vector2);
            virtual(2) fn HandleDragAndDrop(args: TArgs) -> crate::UnityEngine::UIElements::DragVisualMode;
            virtual(3) fn OnDrop(args: TArgs);
            virtual(1) fn SetupDragAndDrop(itemIds: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>, skipText: bool) -> crate::UnityEngine::UIElements::StartDragArgs;
        }
    }
}
