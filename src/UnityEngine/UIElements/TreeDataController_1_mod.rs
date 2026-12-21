use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TreeDataController_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TreeDataController`1", feature = "UnityEngine+UIElements+TreeDataController_1")]
    class TreeDataController_1<T>: __il::Il2CppObject {
        fields {
            pub m_NodeToItemDataDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::Unity::Hierarchy::HierarchyNode, crate::UnityEngine::UIElements::TreeViewItemData_1<T>>>,
            pub m_ItemStack: __il::Gc<crate::System::Collections::Generic::Stack_1<__il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::UnityEngine::UIElements::TreeViewItemData_1<T>>>>>,
            pub m_NodeStack: __il::Gc<crate::System::Collections::Generic::Stack_1<crate::Unity::Hierarchy::HierarchyNode>>,
        }
        methods {
            inst fn ClearNodeToDataDictionary();
            inst fn ConvertTreeViewItemDataToHierarchy(list: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::UIElements::TreeViewItemData_1<T>>>, createNode: __il::Gc<crate::System::Func_2<crate::Unity::Hierarchy::HierarchyNode, crate::Unity::Hierarchy::HierarchyNode>>, updateDictionary: __il::Gc<crate::System::Action_2<i32, crate::Unity::Hierarchy::HierarchyNode>>);
            inst fn GetDataForNode(node: crate::Unity::Hierarchy::HierarchyNode) -> T;
            ctor fn New();
            inst fn UpdateNodeToDataDictionary(node: crate::Unity::Hierarchy::HierarchyNode, item: crate::UnityEngine::UIElements::TreeViewItemData_1<T>);
            inst fn _ctor() = ".ctor";
        }
    }
}
