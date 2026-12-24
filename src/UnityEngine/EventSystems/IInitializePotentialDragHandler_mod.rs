use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+IInitializePotentialDragHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "IInitializePotentialDragHandler", feature = "UnityEngine+EventSystems+IInitializePotentialDragHandler")]
    interface IInitializePotentialDragHandler, contract = IInitializePotentialDragHandler_Methods {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
        }
        methods {
            virtual(0) fn OnInitializePotentialDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
        }
    }
}
