use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+IDragHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "IDragHandler", feature = "UnityEngine+EventSystems+IDragHandler")]
    interface IDragHandler, contract = IDragHandler_Methods {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
        }
        methods {
            virtual(0) fn OnDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
        }
    }
}
