use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DragAndDropUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DragAndDropUtility", feature = "UnityEngine+UIElements+DragAndDropUtility")]
    class DragAndDropUtility: __il::Il2CppObject {
        methods {
            static fn GetDragAndDrop(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>) -> __il::Gc<crate::UnityEngine::UIElements::IDragAndDrop>;
        }
    }
}
