use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IDragAndDrop")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IDragAndDrop", feature = "UnityEngine+UIElements+IDragAndDrop")]
    interface IDragAndDrop, contract = IDragAndDrop_Methods {
        methods {
            virtual(2) fn AcceptDrag();
            virtual(3) fn DragCleanup();
            virtual(4) fn SetVisualMode(visualMode: crate::UnityEngine::UIElements::DragVisualMode);
            virtual(0) fn StartDrag(args: crate::UnityEngine::UIElements::StartDragArgs, pointerPosition: crate::UnityEngine::Vector3);
            virtual(1) fn UpdateDrag(pointerPosition: crate::UnityEngine::Vector3);
            virtual(5) fn get_data() -> __il::Gc<crate::UnityEngine::UIElements::DragAndDropData>;
        }
    }
}
