use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+HandleDragAndDropArgs")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "HandleDragAndDropArgs", feature = "UnityEngine+UIElements+HandleDragAndDropArgs")]
    struct HandleDragAndDropArgs {
        fields {
            pub m_DragAndDropArgs: crate::UnityEngine::UIElements::DragAndDropArgs,
            pub _position_k__BackingField: crate::UnityEngine::Vector2,
        }
        methods {
            inst fn _ctor(position: crate::UnityEngine::Vector2, dragAndDropArgs: crate::UnityEngine::UIElements::DragAndDropArgs) = ".ctor";
        }
    }
}
