use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+CollectionVirtualizationController")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "CollectionVirtualizationController", feature = "UnityEngine+UIElements+CollectionVirtualizationController")]
    class CollectionVirtualizationController: __il::Il2CppObject {
        fields {
            pub m_ScrollView: __il::Gc<crate::UnityEngine::UIElements::ScrollView>,
        }
        methods {
            virtual(19) fn EndDrag(dropIndex: i32);
            virtual(13) fn GetExpectedContentHeight() -> f32;
            virtual(12) fn GetExpectedItemHeight(index: i32) -> f32;
            virtual(11) fn GetIndexFromPosition(position: crate::UnityEngine::Vector2) -> i32;
            ctor fn New(scrollView: __il::Gc<crate::UnityEngine::UIElements::ScrollView>);
            virtual(14) fn OnFocusIn(leafTarget: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            virtual(15) fn OnFocusOut(willFocus: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            virtual(10) fn OnScroll(offset: crate::UnityEngine::Vector2);
            virtual(7) fn Refresh(rebuild: bool);
            virtual(9) fn Resize(_cordl_size: crate::UnityEngine::Vector2);
            virtual(8) fn ScrollToItem(id: i32);
            virtual(18) fn StartDragItem(item: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>);
            virtual(20) fn UnbindAll();
            virtual(16) fn UpdateBackground();
            inst fn _ctor(scrollView: __il::Gc<crate::UnityEngine::UIElements::ScrollView>) = ".ctor";
            virtual(17) fn get_activeItems() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>>>;
            virtual(4) fn get_firstVisibleIndex() -> i32;
            virtual(6) fn get_visibleItemCount() -> i32;
            virtual(5) fn set_firstVisibleIndex(value: i32);
        }
    }
}
