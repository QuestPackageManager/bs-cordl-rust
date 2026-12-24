use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IVRInputModule")]
cordl_type! {
    #[il2cpp("", "IVRInputModule", feature = "IVRInputModule")]
    interface IVRInputModule, contract = IVRInputModule_Methods {
        methods {
            virtual(0) fn add_onProcessMousePressEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::GameObject>>>);
            virtual(2) fn add_pointerDidClickEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::EventSystems::PointerEventData>>>);
            virtual(1) fn remove_onProcessMousePressEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::GameObject>>>);
            virtual(3) fn remove_pointerDidClickEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::EventSystems::PointerEventData>>>);
        }
    }
}
