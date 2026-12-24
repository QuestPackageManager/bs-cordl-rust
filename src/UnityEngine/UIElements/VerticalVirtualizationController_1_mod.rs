use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VerticalVirtualizationController_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VerticalVirtualizationController`1", feature = "UnityEngine+UIElements+VerticalVirtualizationController_1")]
    class VerticalVirtualizationController_1<T>: crate::UnityEngine::UIElements::CollectionVirtualizationController, contract = VerticalVirtualizationController_1_Methods {
        fields {
            pub m_Pool: __il::Gc<crate::UnityEngine::Pool::ObjectPool_1<T>>,
            pub m_CollectionView: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>,
            pub m_ActiveItems: __il::Gc<crate::System::Collections::Generic::List_1<T>>,
            pub m_DraggedItem: T,
            pub m_DeferredScrollToItemIndex: crate::System::Nullable_1<i32>,
            pub m_PerformDeferredScrollToItem: __il::Gc<crate::System::Action>,
            pub m_ScheduleDeferredScrollToItem: __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>,
            pub m_ScrollScheduledItem: __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>,
            pub m_ScrollCallback: __il::Gc<crate::System::Action>,
            pub m_LastFocusedElementIndex: i32,
            pub m_LastFocusedElementTreeChildIndexes: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub m_VisibleItemPredicateDelegate: __il::Gc<crate::System::Func_2<T, bool>>,
            pub m_ScrollInsertionList: __il::Gc<crate::System::Collections::Generic::List_1<T>>,
            pub m_EmptyRows: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        }
        methods {
            virtual(19) fn EndDrag(dropIndex: i32);
            inst fn GetDraggedIndex() -> i32;
            virtual(23) fn GetOrMakeItemAtIndex(activeItemIndex: i32, scrollViewIndex: i32) -> T;
            inst fn HandleFocus(recycledItem: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>, previousIndex: i32);
            inst fn IsContentContainerPanelDirtied() -> bool;
            ctor fn New(collectionView: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>);
            inst fn OnDestroyItem(item: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>);
            inst fn OnDetachFromPanelEvent(evt: __il::Gc<crate::UnityEngine::UIElements::DetachFromPanelEvent>);
            virtual(14) fn OnFocusIn(leafTarget: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            virtual(15) fn OnFocusOut(willFocus: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            virtual(25) fn OnScrollUpdate();
            inst fn PerformDeferredScrollToItem();
            virtual(7) fn Refresh(rebuild: bool);
            virtual(24) fn ReleaseItem(activeItemsIndex: i32);
            inst fn ScheduleDeferredScrollToItem();
            inst fn ScheduleScroll();
            inst fn Setup(recycledItem: T, newIndex: i32);
            inst fn ShouldDeferScrollToItem(index: i32) -> bool;
            inst fn ShouldStopDeferredScrollTo() -> bool;
            virtual(18) fn StartDragItem(item: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>);
            inst fn StopDeferredScrollToItem();
            virtual(20) fn UnbindAll();
            virtual(16) fn UpdateBackground();
            virtual(21) fn VisibleItemPredicate(i: T) -> bool;
            inst fn _ctor(collectionView: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>) = ".ctor";
            virtual(17) fn get_activeItems() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>>>;
            virtual(22) fn get_alwaysRebindOnRefresh() -> bool;
            virtual(4) fn get_firstVisibleIndex() -> i32;
            inst fn get_firstVisibleItem() -> T;
            inst fn get_itemsCount() -> i32;
            inst fn get_lastVisibleItem() -> T;
            inst fn get_serializedData() -> __il::Gc<crate::UnityEngine::UIElements::SerializedVirtualizationData>;
            virtual(6) fn get_visibleItemCount() -> i32;
            virtual(5) fn set_firstVisibleIndex(value: i32);
        }
    }
}
