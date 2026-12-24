use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseTreeViewController")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseTreeViewController", feature = "UnityEngine+UIElements+BaseTreeViewController")]
    class BaseTreeViewController: crate::UnityEngine::UIElements::CollectionViewController, contract = BaseTreeViewController_Methods {
        fields {
            pub m_Hierarchy: __il::Gc<crate::Unity::Hierarchy::Hierarchy>,
            pub m_HierarchyFlattened: __il::Gc<crate::Unity::Hierarchy::HierarchyFlattened>,
            pub m_HierarchyViewModel: __il::Gc<crate::Unity::Hierarchy::HierarchyViewModel>,
            pub m_IdToNodeDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, crate::Unity::Hierarchy::HierarchyNode>>,
            pub m_TreeViewDataProperty: __il::Gc<crate::Unity::Hierarchy::IHierarchyProperty_1<i32>>,
            pub m_HierarchyHasPendingChanged: bool,
            pub itemExpandedChanged: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::TreeViewExpansionChangedArgs>>>,
        }
        methods {
            virtual(29) fn CanChangeExpandedState(id: i32) -> bool;
            inst fn ClearIdToNodeDictionary();
            inst fn CollapseItem(id: i32, collapseAllChildren: bool, refresh: bool);
            inst fn CollapseItemByIndex(index: i32, collapseAllChildren: bool, refresh: bool);
            inst fn CollapseItemByNode(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, collapseAllChildren: bool, refresh: bool);
            inst fn CreateNode(parent: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> crate::Unity::Hierarchy::HierarchyNode;
            inst fn DisposeHierarchy();
            inst fn Exists(id: i32) -> bool;
            inst fn ExpandItem(id: i32, expandAllChildren: bool, refresh: bool);
            inst fn ExpandItemByIndex(index: i32, expandAllChildren: bool, refresh: bool);
            inst fn ExpandItemByNode(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, expandAllChildren: bool, refresh: bool);
            virtual(1) fn Finalize();
            virtual(24) fn GetAllItemIds(rootIds: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>;
            inst fn GetChildIndexForId(id: i32) -> i32;
            virtual(26) fn GetChildrenIds(id: i32) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>;
            inst fn GetChildrenIdsByIndex(index: i32) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>;
            inst fn GetExpandedItemIds(list: __il::Gc<crate::System::Collections::Generic::List_1<i32>>);
            inst fn GetHierarchyNodeById(id: i32) -> crate::Unity::Hierarchy::HierarchyNode;
            inst fn GetHierarchyNodeByIndex(index: i32) -> crate::Unity::Hierarchy::HierarchyNode;
            virtual(12) fn GetIdForIndex(index: i32) -> i32;
            inst fn GetIndentationDepth(id: i32) -> i32;
            inst fn GetIndentationDepthByIndex(index: i32) -> i32;
            virtual(11) fn GetIndexForId(id: i32) -> i32;
            virtual(25) fn GetParentId(id: i32) -> i32;
            virtual(28) fn HasChildren(id: i32) -> bool;
            inst fn HasChildrenByIndex(index: i32) -> bool;
            virtual(16) fn InvokeBindItem(reusableItem: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>, index: i32);
            virtual(18) fn InvokeDestroyItem(reusableItem: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>);
            virtual(14) fn InvokeMakeItem(reusableItem: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>);
            inst fn IsChildOf(childId: i32, id: i32) -> bool;
            inst fn IsExpanded(id: i32) -> bool;
            inst fn IsExpandedByIndex(index: i32) -> bool;
            inst fn IsIndexValid(index: i32) -> bool;
            inst fn IsViewDataKeyEnabled() -> bool;
            virtual(27) fn Move(id: i32, newParentId: i32, childIndex: i32, rebuildTree: bool);
            ctor fn New();
            inst fn OnItemPointerUp(evt: __il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>);
            inst fn OnToggleValueChanged(evt: __il::Gc<crate::UnityEngine::UIElements::ChangeEvent_1<bool>>);
            inst fn OnViewDataReadyUpdateNodes();
            inst fn PostInitRegistration(treeItem: __il::Gc<crate::UnityEngine::UIElements::ReusableTreeViewItem>);
            virtual(19) fn PreRefresh();
            inst fn RaiseItemExpandedChanged(id: i32, isExpanded: bool, isAppliedToAllChildren: bool);
            inst fn RaiseItemParentChanged(id: i32, newParentId: i32);
            inst fn UpdateHierarchy();
            inst fn UpdateIdToNodeDictionary(id: i32, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, isAdd: bool);
            inst fn UpdateSortOrder(newParent: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, insertedNode: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, insertedIndex: i32);
            inst fn _ctor() = ".ctor";
            inst fn add_itemExpandedChanged(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::TreeViewExpansionChangedArgs>>>);
            inst fn get_baseTreeView() -> __il::Gc<crate::UnityEngine::UIElements::BaseTreeView>;
            inst fn get_hierarchy() -> __il::Gc<crate::Unity::Hierarchy::Hierarchy>;
            virtual(5) fn get_itemsSource() -> __il::Gc<crate::System::Collections::IList>;
            inst fn remove_itemExpandedChanged(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::TreeViewExpansionChangedArgs>>>);
            inst fn set_hierarchy(value: __il::Gc<crate::Unity::Hierarchy::Hierarchy>);
            virtual(6) fn set_itemsSource(value: __il::Gc<crate::System::Collections::IList>);
        }
    }
}
