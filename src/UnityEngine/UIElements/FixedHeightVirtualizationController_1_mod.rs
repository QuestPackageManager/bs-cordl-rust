use crate::__cordl::prelude::*;
// The parent, `crate::UnityEngine::UIElements::VerticalVirtualizationController_1<T>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_UnityEngine+UIElements+FixedHeightVirtualizationController_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "FixedHeightVirtualizationController`1", feature = "UnityEngine+UIElements+FixedHeightVirtualizationController_1")]
    class FixedHeightVirtualizationController_1<T>: crate::UnityEngine::UIElements::VerticalVirtualizationController_1<T>, parent_fields = 0x18 {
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
            pub m_ScrolledToItemIndex: crate::System::Nullable_1<i32>,
            pub m_ForcedScroll: bool,
        }
        methods {
            virtual(19) fn EndDrag(dropIndex: i32);
            virtual(13) fn GetExpectedContentHeight() -> f32;
            virtual(12) fn GetExpectedItemHeight(index: i32) -> f32;
            virtual(11) fn GetIndexFromPosition(position: crate::UnityEngine::Vector2) -> i32;
            virtual(23) fn GetOrMakeItemAtIndex(activeItemIndex: i32, scrollViewIndex: i32) -> T;
            ctor fn New(collectionView: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>);
            inst fn OnGeometryChangedEvent(evt: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            virtual(10) fn OnScroll(scrollOffset: crate::UnityEngine::Vector2);
            virtual(25) fn OnScrollUpdate();
            virtual(9) fn Resize(_cordl_size: crate::UnityEngine::Vector2);
            virtual(8) fn ScrollToItem(index: i32);
            virtual(21) fn VisibleItemPredicate(i: T) -> bool;
            inst fn _ctor(collectionView: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>) = ".ctor";
            inst fn get_resolvedItemHeight() -> f32;
        }
    }
}
