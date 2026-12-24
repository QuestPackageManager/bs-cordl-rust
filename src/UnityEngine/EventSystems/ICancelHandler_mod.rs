use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+ICancelHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "ICancelHandler", feature = "UnityEngine+EventSystems+ICancelHandler")]
    interface ICancelHandler, contract = ICancelHandler_Methods {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
        }
        methods {
            virtual(0) fn OnCancel(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
        }
    }
}
