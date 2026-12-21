use crate::__cordl::prelude::*;
// The parent, `crate::UnityEngine::UIElements::VerticalVirtualizationController_1<T>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DynamicHeightVirtualizationController_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DynamicHeightVirtualizationController`1", feature = "UnityEngine+UIElements+DynamicHeightVirtualizationController_1")]
    class DynamicHeightVirtualizationController_1<T>: crate::UnityEngine::UIElements::VerticalVirtualizationController_1<T>, parent_fields = 0x18 {
        __cordl_parent_m_Pool: __il::Gc<crate::UnityEngine::Pool::ObjectPool_1<T>>,
        __cordl_parent_m_CollectionView: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>,
        __cordl_parent_m_ActiveItems: __il::Gc<crate::System::Collections::Generic::List_1<T>>,
        __cordl_parent_m_DraggedItem: T,
        __cordl_parent_m_DeferredScrollToItemIndex: crate::System::Nullable_1<i32>,
        __cordl_parent_m_PerformDeferredScrollToItem: __il::Gc<crate::System::Action>,
        __cordl_parent_m_ScheduleDeferredScrollToItem: __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>,
        __cordl_parent_m_ScrollScheduledItem: __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>,
        __cordl_parent_m_ScrollCallback: __il::Gc<crate::System::Action>,
        __cordl_parent_m_LastFocusedElementIndex: i32,
        __cordl_parent_m_LastFocusedElementTreeChildIndexes: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
        __cordl_parent_m_VisibleItemPredicateDelegate: __il::Gc<crate::System::Func_2<T, bool>>,
        __cordl_parent_m_ScrollInsertionList: __il::Gc<crate::System::Collections::Generic::List_1<T>>,
        __cordl_parent_m_EmptyRows: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
    } {
        fields {
            pub m_HighestCachedIndex: i32,
            pub m_ItemHeightCache: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, f32>>,
            pub m_ContentHeightCache: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, crate::UnityEngine::UIElements::DynamicHeightVirtualizationController_1_ContentHeightCacheInfo<T>>>,
            pub m_WaitingCache: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>,
            pub m_ScrolledToItemIndex: crate::System::Nullable_1<i32>,
            pub m_ForcedFirstVisibleItem: i32,
            pub m_ForcedLastVisibleItem: i32,
            pub m_StickToBottom: bool,
            pub m_LastChange: crate::UnityEngine::UIElements::DynamicHeightVirtualizationController_1_VirtualizationChange<T>,
            pub m_ScrollDirection: crate::UnityEngine::UIElements::DynamicHeightVirtualizationController_1_ScrollDirection<T>,
            pub m_DelayedScrollOffset: crate::UnityEngine::Vector2,
            pub m_AccumulatedHeight: f32,
            pub m_MinimumItemHeight: f32,
            pub m_FillCallback: __il::Gc<crate::System::Action>,
            pub m_ScrollResetCallback: __il::Gc<crate::System::Action>,
            pub m_GeometryChangedCallback: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>>>,
            pub m_ScheduledItem: __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>,
            pub m_ScrollResetScheduledItem: __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>,
            pub m_RefreshScrollOffsetScheduledItem: __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>,
            pub m_IndexOutOfBoundsPredicate: __il::Gc<crate::System::Predicate_1<i32>>,
            pub m_FillExecuted: bool,
            pub m_TimeSinceFillScheduledMs: i64,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+DynamicHeightVirtualizationController_1+ContentHeightCacheInfo")]
            pub ContentHeightCacheInfo = crate::UnityEngine::UIElements::DynamicHeightVirtualizationController_1_ContentHeightCacheInfo<T>;
            #[cfg(feature = "UnityEngine+UIElements+DynamicHeightVirtualizationController_1+ScrollDirection")]
            pub ScrollDirection = crate::UnityEngine::UIElements::DynamicHeightVirtualizationController_1_ScrollDirection<T>;
            #[cfg(feature = "UnityEngine+UIElements+DynamicHeightVirtualizationController_1+VirtualizationChange")]
            pub VirtualizationChange = crate::UnityEngine::UIElements::DynamicHeightVirtualizationController_1_VirtualizationChange<T>;
        }
        methods {
            inst fn ApplyScrollViewUpdate(dimensionsOnly: bool);
            inst fn CleanItemHeightCache();
            inst fn CycleItems(firstIndex: i32);
            virtual(19) fn EndDrag(dropIndex: i32);
            inst fn Fill();
            inst fn GetCachedContentHeight(index: i32) -> crate::UnityEngine::UIElements::DynamicHeightVirtualizationController_1_ContentHeightCacheInfo<T>;
            inst fn GetContentHeightForIndex(lastIndex: i32) -> f32;
            virtual(13) fn GetExpectedContentHeight() -> f32;
            virtual(12) fn GetExpectedItemHeight(index: i32) -> f32;
            inst fn GetFirstVisibleItem(offset: f32) -> i32;
            virtual(11) fn GetIndexFromPosition(position: crate::UnityEngine::Vector2) -> i32;
            virtual(23) fn GetOrMakeItemAtIndex(activeItemIndex: i32, scrollViewIndex: i32) -> T;
            inst fn HideItem(activeItemsIndex: i32);
            inst fn IsIndexOutOfBounds(i: i32) -> bool;
            inst fn MarkWaitingForLayout(item: T);
            inst fn NeedsFill() -> bool;
            ctor fn New(collectionView: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>);
            inst fn OnDetachFromPanelEvent(evt: __il::Gc<crate::UnityEngine::UIElements::DetachFromPanelEvent>);
            inst fn OnGeometryChangedEvent(_cordl__: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            inst fn OnRecycledItemGeometryChanged(item: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>);
            virtual(10) fn OnScroll(scrollOffset: crate::UnityEngine::Vector2);
            virtual(25) fn OnScrollUpdate();
            virtual(7) fn Refresh(rebuild: bool);
            inst fn RefreshScrollOffset();
            inst fn RegisterItemHeight(index: i32, height: f32);
            virtual(24) fn ReleaseItem(activeItemsIndex: i32);
            inst fn ResetScroll();
            virtual(9) fn Resize(_cordl_size: crate::UnityEngine::Vector2);
            inst fn ScheduleFill();
            inst fn ScheduleScrollDirectionReset();
            virtual(8) fn ScrollToItem(index: i32);
            virtual(18) fn StartDragItem(item: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>);
            inst fn UnregisterItemHeight(index: i32);
            inst fn UpdateAnchor();
            inst fn UpdateRegisteredHeight(item: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>) -> bool;
            inst fn UpdateScrollViewContainer(previousHeight: f32, newHeight: f32);
            inst fn _GetContentHeightForIndex_g__GetContentHeightFromCachedHeight_67_0(index: i32, heightInfo: __il::ByRef<crate::UnityEngine::UIElements::DynamicHeightVirtualizationController_1_ContentHeightCacheInfo<T>>, arg2: __il::ByRefMut<__il::ValueTypePadding<16>>) -> f32 = "<GetContentHeightForIndex>g__GetContentHeightFromCachedHeight|67_0";
            inst fn _ctor(collectionView: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>) = ".ctor";
            virtual(22) fn get_alwaysRebindOnRefresh() -> bool;
            inst fn get_anchorOffset() -> f32;
            inst fn get_anchoredIndex() -> i32;
            inst fn get_contentHeight() -> f32;
            inst fn get_contentPadding() -> f32;
            inst fn get_defaultExpectedHeight() -> f32;
            inst fn get_viewportMaxOffset() -> f32;
            inst fn set_anchorOffset(value: f32);
            inst fn set_anchoredIndex(value: i32);
            inst fn set_contentHeight(value: f32);
            inst fn set_contentPadding(value: f32);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+DynamicHeightVirtualizationController_1+ContentHeightCacheInfo"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DynamicHeightVirtualizationController`1/ContentHeightCacheInfo", feature = "UnityEngine+UIElements+DynamicHeightVirtualizationController_1+ContentHeightCacheInfo")]
    struct DynamicHeightVirtualizationController_1_ContentHeightCacheInfo<T> {
        fields {
            pub sum: f32,
            pub count: i32,
        }
        methods {
            inst fn _ctor(sum: f32, count: i32) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+DynamicHeightVirtualizationController_1+ScrollDirection"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DynamicHeightVirtualizationController`1/ScrollDirection")]
    enum DynamicHeightVirtualizationController_1_ScrollDirection<T>: i32 {
        Down = 2i32,
        Idle = 0i32,
        Up = 1i32,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+DynamicHeightVirtualizationController_1+VirtualizationChange"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DynamicHeightVirtualizationController`1/VirtualizationChange")]
    enum DynamicHeightVirtualizationController_1_VirtualizationChange<T>: i32 {
        ForcedScroll = 3i32,
        None = 0i32,
        Resize = 1i32,
        Scroll = 2i32,
    }
}
