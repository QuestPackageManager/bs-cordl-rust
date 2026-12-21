use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PointerCaptureOutEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerCaptureOutEvent", feature = "UnityEngine+UIElements+PointerCaptureOutEvent")]
    class PointerCaptureOutEvent: crate::UnityEngine::UIElements::PointerCaptureEventBase_1<__il::Gc<crate::UnityEngine::UIElements::PointerCaptureOutEvent>> {
        methods {
            ctor fn New();
            virtual(7) fn PreDispatch(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            inst fn _ctor() = ".ctor";
        }
    }
}
