use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+IPointerEnterHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "IPointerEnterHandler", feature = "UnityEngine+EventSystems+IPointerEnterHandler")]
    interface IPointerEnterHandler, contract = IPointerEnterHandler_Methods {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
        }
        methods {
            virtual(0) fn OnPointerEnter(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
        }
    }
}
