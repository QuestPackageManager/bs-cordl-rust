use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+IBeginDragHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "IBeginDragHandler", feature = "UnityEngine+EventSystems+IBeginDragHandler")]
    interface IBeginDragHandler, contract = IBeginDragHandler_Methods {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
        }
        methods {
            virtual(0) fn OnBeginDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
        }
    }
}
