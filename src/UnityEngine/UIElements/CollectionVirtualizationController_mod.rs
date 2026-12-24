use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+CollectionVirtualizationController")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "CollectionVirtualizationController", feature = "UnityEngine+UIElements+CollectionVirtualizationController")]
    class CollectionVirtualizationController: __il::Il2CppObject, contract = CollectionVirtualizationController_Methods {
        fields {
            pub m_ScrollView: __il::Gc<crate::UnityEngine::UIElements::ScrollView>,
        }
        methods {
            abstract(19) fn EndDrag(dropIndex: i32);
            abstract(13) fn GetExpectedContentHeight() -> f32;
            abstract(12) fn GetExpectedItemHeight(index: i32) -> f32;
            abstract(11) fn GetIndexFromPosition(position: crate::UnityEngine::Vector2) -> i32;
            ctor fn New(scrollView: __il::Gc<crate::UnityEngine::UIElements::ScrollView>);
            abstract(14) fn OnFocusIn(leafTarget: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            abstract(15) fn OnFocusOut(willFocus: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            abstract(10) fn OnScroll(offset: crate::UnityEngine::Vector2);
            abstract(7) fn Refresh(rebuild: bool);
            abstract(9) fn Resize(_cordl_size: crate::UnityEngine::Vector2);
            abstract(8) fn ScrollToItem(id: i32);
            abstract(18) fn StartDragItem(item: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>);
            abstract(20) fn UnbindAll();
            abstract(16) fn UpdateBackground();
            inst fn _ctor(scrollView: __il::Gc<crate::UnityEngine::UIElements::ScrollView>) = ".ctor";
            abstract(17) fn get_activeItems() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>>>;
            abstract(4) fn get_firstVisibleIndex() -> i32;
            abstract(6) fn get_visibleItemCount() -> i32;
            abstract(5) fn set_firstVisibleIndex(value: i32);
        }
    }
}
