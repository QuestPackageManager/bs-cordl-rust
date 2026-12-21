use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DefaultTreeViewController_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DefaultTreeViewController`1", feature = "UnityEngine+UIElements+DefaultTreeViewController_1")]
    class DefaultTreeViewController_1<T>: crate::UnityEngine::UIElements::TreeViewController {
        fields {
            pub m_TreeDataController: __il::Gc<crate::UnityEngine::UIElements::TreeDataController_1<T>>,
        }
        methods {
            virtual(13) fn GetItemForIndex(index: i32) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            inst fn SetRootItems(items: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::UIElements::TreeViewItemData_1<T>>>);
            inst fn _SetRootItems_b__6_0(node: crate::Unity::Hierarchy::HierarchyNode) -> crate::Unity::Hierarchy::HierarchyNode = "<SetRootItems>b__6_0";
            inst fn _SetRootItems_b__6_1(id: i32, node: crate::Unity::Hierarchy::HierarchyNode) = "<SetRootItems>b__6_1";
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_itemsSource() -> __il::Gc<crate::System::Collections::IList>;
            inst fn get_treeDataController() -> __il::Gc<crate::UnityEngine::UIElements::TreeDataController_1<T>>;
            virtual(6) fn set_itemsSource(value: __il::Gc<crate::System::Collections::IList>);
        }
    }
}
