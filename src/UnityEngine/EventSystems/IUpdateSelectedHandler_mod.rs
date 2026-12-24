use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+IUpdateSelectedHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "IUpdateSelectedHandler", feature = "UnityEngine+EventSystems+IUpdateSelectedHandler")]
    interface IUpdateSelectedHandler, contract = IUpdateSelectedHandler_Methods {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
        }
        methods {
            virtual(0) fn OnUpdateSelected(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
        }
    }
}
