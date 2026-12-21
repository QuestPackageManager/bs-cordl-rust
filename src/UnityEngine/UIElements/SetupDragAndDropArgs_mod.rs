use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+SetupDragAndDropArgs")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "SetupDragAndDropArgs", feature = "UnityEngine+UIElements+SetupDragAndDropArgs")]
    struct SetupDragAndDropArgs {
        fields {
            pub draggedElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub selectedIds: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>,
            pub startDragArgs: crate::UnityEngine::UIElements::StartDragArgs,
        }
        methods {
            inst fn _ctor(draggedElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, selectedIds: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>, startDragArgs: crate::UnityEngine::UIElements::StartDragArgs) = ".ctor";
        }
    }
}
