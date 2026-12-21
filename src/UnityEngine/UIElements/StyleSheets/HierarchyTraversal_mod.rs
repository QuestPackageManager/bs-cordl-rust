use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+HierarchyTraversal")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "HierarchyTraversal", feature = "UnityEngine+UIElements+StyleSheets+HierarchyTraversal")]
    class HierarchyTraversal: __il::Il2CppObject {
        methods {
            ctor fn New();
            inst fn Recurse(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, depth: i32);
            virtual(4) fn Traverse(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            virtual(5) fn TraverseRecursive(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, depth: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
