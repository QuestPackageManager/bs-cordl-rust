use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+IDeselectHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "IDeselectHandler", feature = "UnityEngine+EventSystems+IDeselectHandler")]
    interface IDeselectHandler, contract = IDeselectHandler_Methods {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
        }
        methods {
            virtual(0) fn OnDeselect(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
        }
    }
}
