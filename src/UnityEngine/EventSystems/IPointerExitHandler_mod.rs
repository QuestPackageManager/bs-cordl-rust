use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+IPointerExitHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "IPointerExitHandler", feature = "UnityEngine+EventSystems+IPointerExitHandler")]
    interface IPointerExitHandler, contract = IPointerExitHandler_Methods {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
        }
        methods {
            virtual(0) fn OnPointerExit(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
        }
    }
}
