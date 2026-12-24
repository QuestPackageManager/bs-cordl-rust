use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+IPointerUpHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "IPointerUpHandler", feature = "UnityEngine+EventSystems+IPointerUpHandler")]
    interface IPointerUpHandler, contract = IPointerUpHandler_Methods {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
        }
        methods {
            virtual(0) fn OnPointerUp(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
        }
    }
}
