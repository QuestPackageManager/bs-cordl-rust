use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+ISubmitHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "ISubmitHandler", feature = "UnityEngine+EventSystems+ISubmitHandler")]
    interface ISubmitHandler, contract = ISubmitHandler_Methods {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
        }
        methods {
            virtual(0) fn OnSubmit(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
        }
    }
}
