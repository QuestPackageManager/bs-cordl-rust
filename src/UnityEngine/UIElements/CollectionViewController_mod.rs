use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+CollectionViewController")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "CollectionViewController", feature = "UnityEngine+UIElements+CollectionViewController")]
    class CollectionViewController: __il::Il2CppObject, contract = CollectionViewController_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_View: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>,
            pub m_ItemsSource: __il::Gc<crate::System::Collections::IList>,
            pub itemsSourceChanged: __il::Gc<crate::System::Action>,
            pub itemIndexChanged: __il::Gc<crate::System::Action_2<i32, i32>>,
        }
        methods {
            abstract(21) fn BindItem(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, index: i32);
            abstract(23) fn DestroyItem(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            virtual(8) fn Dispose();
            virtual(12) fn GetIdForIndex(index: i32) -> i32;
            virtual(11) fn GetIndexForId(id: i32) -> i32;
            virtual(13) fn GetItemForIndex(index: i32) -> __il::Gc<__il::Il2CppObject>;
            virtual(9) fn GetItemsCount() -> i32;
            virtual(10) fn GetItemsMinCount() -> i32;
            virtual(16) fn InvokeBindItem(reusableItem: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>, index: i32);
            virtual(18) fn InvokeDestroyItem(reusableItem: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>);
            virtual(14) fn InvokeMakeItem(reusableItem: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>);
            virtual(17) fn InvokeUnbindItem(reusableItem: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>, index: i32);
            abstract(20) fn MakeItem() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            ctor fn New();
            virtual(19) fn PreRefresh();
            virtual(7) fn PrepareView();
            inst fn RaiseItemIndexChanged(srcIndex: i32, dstIndex: i32);
            inst fn RaiseItemsSourceChanged();
            virtual(15) fn SetBindingContext(reusableItem: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>, index: i32);
            inst fn SetHierarchyViewModelWithoutNotify(source: __il::Gc<crate::Unity::Hierarchy::HierarchyViewModel>);
            inst fn SetView(collectionView: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>);
            abstract(22) fn UnbindItem(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, index: i32);
            inst fn _ctor() = ".ctor";
            inst fn add_itemIndexChanged(value: __il::Gc<crate::System::Action_2<i32, i32>>);
            inst fn add_itemsSourceChanged(value: __il::Gc<crate::System::Action>);
            virtual(5) fn get_itemsSource() -> __il::Gc<crate::System::Collections::IList>;
            inst fn get_view() -> __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>;
            inst fn remove_itemIndexChanged(value: __il::Gc<crate::System::Action_2<i32, i32>>);
            inst fn remove_itemsSourceChanged(value: __il::Gc<crate::System::Action>);
            virtual(6) fn set_itemsSource(value: __il::Gc<crate::System::Collections::IList>);
        }
    }
}
