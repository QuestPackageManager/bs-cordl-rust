use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Internal+MultiColumnHeaderColumnSortIndicator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Internal", "MultiColumnHeaderColumnSortIndicator", feature = "UnityEngine+UIElements+Internal+MultiColumnHeaderColumnSortIndicator")]
    class MultiColumnHeaderColumnSortIndicator: crate::UnityEngine::UIElements::VisualElement {
        fields {
            pub m_IndexLabel: __il::Gc<crate::UnityEngine::UIElements::Label>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_sortOrderLabel(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
