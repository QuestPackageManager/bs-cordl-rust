use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TreeViewController")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TreeViewController", feature = "UnityEngine+UIElements+TreeViewController")]
    class TreeViewController: crate::UnityEngine::UIElements::BaseTreeViewController, contract = TreeViewController_Methods {
        methods {
            virtual(21) fn BindItem(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, index: i32);
            virtual(23) fn DestroyItem(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            virtual(20) fn MakeItem() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            ctor fn New();
            virtual(22) fn UnbindItem(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, index: i32);
            inst fn _ctor() = ".ctor";
            inst fn get_treeView() -> __il::Gc<crate::UnityEngine::UIElements::TreeView>;
        }
    }
}
