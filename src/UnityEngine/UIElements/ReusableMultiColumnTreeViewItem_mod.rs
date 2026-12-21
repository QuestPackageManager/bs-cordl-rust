use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ReusableMultiColumnTreeViewItem")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ReusableMultiColumnTreeViewItem", feature = "UnityEngine+UIElements+ReusableMultiColumnTreeViewItem")]
    class ReusableMultiColumnTreeViewItem: crate::UnityEngine::UIElements::ReusableTreeViewItem {
        methods {
            inst fn Init_Columns1(container: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, columns: __il::Gc<crate::UnityEngine::UIElements::Columns>) = "Init";
            virtual(5) fn Init_VisualElement0(item: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) = "Init";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_rootElement() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
        }
    }
}
