use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+CanStartDragArgs")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "CanStartDragArgs", feature = "UnityEngine+UIElements+CanStartDragArgs")]
    struct CanStartDragArgs {
        fields {
            pub draggedElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub id: i32,
            pub selectedIds: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>,
            pub modifiers: crate::UnityEngine::EventModifiers,
        }
        methods {
            inst fn _ctor(draggedElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: i32, selectedIds: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>, modifiers: crate::UnityEngine::EventModifiers) = ".ctor";
        }
    }
}
