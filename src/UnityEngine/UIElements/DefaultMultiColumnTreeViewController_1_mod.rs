use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DefaultMultiColumnTreeViewController_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DefaultMultiColumnTreeViewController`1", feature = "UnityEngine+UIElements+DefaultMultiColumnTreeViewController_1")]
    class DefaultMultiColumnTreeViewController_1<T>: crate::UnityEngine::UIElements::MultiColumnTreeViewController {
        fields {
            pub m_TreeDataController: __il::Gc<crate::UnityEngine::UIElements::TreeDataController_1<T>>,
        }
        methods {
            virtual(13) fn GetItemForIndex(index: i32) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(columns: __il::Gc<crate::UnityEngine::UIElements::Columns>, sortDescriptions: __il::Gc<crate::UnityEngine::UIElements::SortColumnDescriptions>, sortedColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>>>);
            inst fn SetRootItems(items: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::UIElements::TreeViewItemData_1<T>>>);
            inst fn _SetRootItems_b__7_0(node: crate::Unity::Hierarchy::HierarchyNode) -> crate::Unity::Hierarchy::HierarchyNode = "<SetRootItems>b__7_0";
            inst fn _SetRootItems_b__7_1(id: i32, node: crate::Unity::Hierarchy::HierarchyNode) = "<SetRootItems>b__7_1";
            inst fn _ctor(columns: __il::Gc<crate::UnityEngine::UIElements::Columns>, sortDescriptions: __il::Gc<crate::UnityEngine::UIElements::SortColumnDescriptions>, sortedColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>>>) = ".ctor";
            virtual(5) fn get_itemsSource() -> __il::Gc<crate::System::Collections::IList>;
            inst fn get_treeDataController() -> __il::Gc<crate::UnityEngine::UIElements::TreeDataController_1<T>>;
            virtual(6) fn set_itemsSource(value: __il::Gc<crate::System::Collections::IList>);
        }
    }
}
