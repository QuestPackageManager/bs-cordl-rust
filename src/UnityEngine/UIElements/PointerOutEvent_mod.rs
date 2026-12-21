use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PointerOutEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerOutEvent", feature = "UnityEngine+UIElements+PointerOutEvent")]
    class PointerOutEvent: crate::UnityEngine::UIElements::PointerEventBase_1<__il::Gc<crate::UnityEngine::UIElements::PointerOutEvent>> {
        methods {
            virtual(10) fn Dispatch(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
