use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ReusableMultiColumnListViewItem")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ReusableMultiColumnListViewItem", feature = "UnityEngine+UIElements+ReusableMultiColumnListViewItem")]
    class ReusableMultiColumnListViewItem: crate::UnityEngine::UIElements::ReusableListViewItem {
        methods {
            inst fn Init_Columns__cordl_bool1(container: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, columns: __il::Gc<crate::UnityEngine::UIElements::Columns>, usesAnimatedDrag: bool) = "Init";
            virtual(5) fn Init_VisualElement0(item: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) = "Init";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_rootElement() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
        }
    }
}
