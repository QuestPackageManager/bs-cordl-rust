use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TabDragLocationPreview")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TabDragLocationPreview", feature = "UnityEngine+UIElements+TabDragLocationPreview")]
    class TabDragLocationPreview: crate::UnityEngine::UIElements::VisualElement {
        fields {
            pub m_Preview: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_preview() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
        }
    }
}
