use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+IPointerMoveHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "IPointerMoveHandler", feature = "UnityEngine+EventSystems+IPointerMoveHandler")]
    interface IPointerMoveHandler, contract = IPointerMoveHandler_Methods {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
        }
        methods {
            virtual(0) fn OnPointerMove(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
        }
    }
}
