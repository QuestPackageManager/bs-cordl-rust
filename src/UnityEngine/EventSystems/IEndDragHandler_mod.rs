use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+IEndDragHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "IEndDragHandler", feature = "UnityEngine+EventSystems+IEndDragHandler")]
    interface IEndDragHandler, contract = IEndDragHandler_Methods {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
        }
        methods {
            virtual(0) fn OnEndDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
        }
    }
}
