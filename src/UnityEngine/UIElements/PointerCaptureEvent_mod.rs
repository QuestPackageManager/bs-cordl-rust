use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PointerCaptureEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerCaptureEvent", feature = "UnityEngine+UIElements+PointerCaptureEvent")]
    class PointerCaptureEvent: crate::UnityEngine::UIElements::PointerCaptureEventBase_1<__il::Gc<crate::UnityEngine::UIElements::PointerCaptureEvent>> {
        methods {
            ctor fn New();
            virtual(7) fn PreDispatch(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            inst fn _ctor() = ".ctor";
        }
    }
}
