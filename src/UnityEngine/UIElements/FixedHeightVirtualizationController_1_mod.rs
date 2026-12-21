use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+FixedHeightVirtualizationController_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "FixedHeightVirtualizationController`1", feature = "UnityEngine+UIElements+FixedHeightVirtualizationController_1")]
    class FixedHeightVirtualizationController_1<T>: crate::UnityEngine::UIElements::VerticalVirtualizationController_1<T> {
        fields {
            pub m_ScrolledToItemIndex: crate::System::Nullable_1<i32>,
        }
        methods {
            virtual(19) fn EndDrag(dropIndex: i32);
            virtual(13) fn GetExpectedContentHeight() -> f32;
            virtual(12) fn GetExpectedItemHeight(index: i32) -> f32;
            virtual(11) fn GetIndexFromPosition(position: crate::UnityEngine::Vector2) -> i32;
            virtual(23) fn GetOrMakeItemAtIndex(activeItemIndex: i32, scrollViewIndex: i32) -> T;
            ctor fn New(collectionView: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>);
            inst fn OnGeometryChangedEvent(_cordl__: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            virtual(10) fn OnScroll(scrollOffset: crate::UnityEngine::Vector2);
            virtual(9) fn Resize(_cordl_size: crate::UnityEngine::Vector2);
            virtual(8) fn ScrollToItem(index: i32);
            virtual(21) fn VisibleItemPredicate(i: T) -> bool;
            inst fn _ctor(collectionView: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>) = ".ctor";
            inst fn get_resolvedItemHeight() -> f32;
        }
    }
}
