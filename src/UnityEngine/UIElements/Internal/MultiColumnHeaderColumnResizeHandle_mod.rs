use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Internal+MultiColumnHeaderColumnResizeHandle")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Internal", "MultiColumnHeaderColumnResizeHandle", feature = "UnityEngine+UIElements+Internal+MultiColumnHeaderColumnResizeHandle")]
    class MultiColumnHeaderColumnResizeHandle: crate::UnityEngine::UIElements::VisualElement {
        fields {
            pub _dragArea_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_dragArea() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
        }
    }
}
