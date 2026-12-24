use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseListViewController")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseListViewController", feature = "UnityEngine+UIElements+BaseListViewController")]
    class BaseListViewController: crate::UnityEngine::UIElements::CollectionViewController, contract = BaseListViewController_Methods {
        fields {
            pub itemsSourceSizeChanged: __il::Gc<crate::System::Action>,
            pub itemsAdded: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>>>,
            pub itemsRemoved: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>>>,
        }
        methods {
            virtual(25) fn AddItems(itemCount: i32);
            static fn AddToArray(source: __il::Gc<crate::System::Array>, itemCount: i32) -> __il::Gc<crate::System::Array>;
            virtual(30) fn ClearItems();
            inst fn EnsureItemSourceCanBeResized();
            virtual(16) fn InvokeBindItem(reusableItem: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>, index: i32);
            virtual(14) fn InvokeMakeItem(reusableItem: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>);
            virtual(26) fn Move(index: i32, newIndex: i32);
            virtual(24) fn NeedsDragHandle(index: i32) -> bool;
            ctor fn New();
            inst fn PostInitRegistration(listItem: __il::Gc<crate::UnityEngine::UIElements::ReusableListViewItem>);
            inst fn RaiseItemsAdded(indices: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>);
            inst fn RaiseItemsRemoved(indices: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>);
            inst fn RaiseOnSizeChanged();
            static fn RemoveFromArray(source: __il::Gc<crate::System::Array>, indicesToRemove: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) -> __il::Gc<crate::System::Array>;
            virtual(27) fn RemoveItem(index: i32);
            virtual(28) fn RemoveItems_List_1_0(indices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) = "RemoveItems";
            virtual(29) fn RemoveItems_i32_1(itemCount: i32) = "RemoveItems";
            virtual(15) fn SetBindingContext(reusableItem: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>, index: i32);
            inst fn Swap(lhs: i32, rhs: i32);
            static fn _AddItems_g__IsGenericList_19_0(t: __il::Gc<crate::System::Type>) -> bool = "<AddItems>g__IsGenericList|19_0";
            inst fn _ctor() = ".ctor";
            inst fn add_itemsAdded(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>>>);
            inst fn add_itemsRemoved(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>>>);
            inst fn add_itemsSourceSizeChanged(value: __il::Gc<crate::System::Action>);
            inst fn get_baseListView() -> __il::Gc<crate::UnityEngine::UIElements::BaseListView>;
            inst fn remove_itemsAdded(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>>>);
            inst fn remove_itemsRemoved(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>>>);
            inst fn remove_itemsSourceSizeChanged(value: __il::Gc<crate::System::Action>);
        }
    }
}
