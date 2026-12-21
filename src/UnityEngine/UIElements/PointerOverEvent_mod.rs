use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PointerOverEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerOverEvent", feature = "UnityEngine+UIElements+PointerOverEvent")]
    class PointerOverEvent: crate::UnityEngine::UIElements::PointerEventBase_1<__il::Gc<crate::UnityEngine::UIElements::PointerOverEvent>> {
        methods {
            virtual(10) fn Dispatch(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
