use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+IPointerDownHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "IPointerDownHandler", feature = "UnityEngine+EventSystems+IPointerDownHandler")]
    interface IPointerDownHandler, contract = IPointerDownHandler_Methods {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
        }
        methods {
            virtual(0) fn OnPointerDown(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
        }
    }
}
