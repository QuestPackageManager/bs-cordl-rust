use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IEventHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IEventHandler", feature = "UnityEngine+UIElements+IEventHandler")]
    interface IEventHandler, contract = IEventHandler_Methods {
        methods {
            virtual(0) fn SendEvent(e: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
        }
    }
}
