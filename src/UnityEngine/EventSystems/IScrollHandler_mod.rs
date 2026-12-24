use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+IScrollHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "IScrollHandler", feature = "UnityEngine+EventSystems+IScrollHandler")]
    interface IScrollHandler, contract = IScrollHandler_Methods {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
        }
        methods {
            virtual(0) fn OnScroll(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
        }
    }
}
