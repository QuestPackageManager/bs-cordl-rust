use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+IPointerClickHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "IPointerClickHandler", feature = "UnityEngine+EventSystems+IPointerClickHandler")]
    interface IPointerClickHandler {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
        }
        methods {
            virtual(0) fn OnPointerClick(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
        }
    }
}
