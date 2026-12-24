use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+ISelectHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "ISelectHandler", feature = "UnityEngine+EventSystems+ISelectHandler")]
    interface ISelectHandler, contract = ISelectHandler_Methods {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
        }
        methods {
            virtual(0) fn OnSelect(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
        }
    }
}
