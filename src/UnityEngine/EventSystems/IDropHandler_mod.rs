use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+IDropHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "IDropHandler", feature = "UnityEngine+EventSystems+IDropHandler")]
    interface IDropHandler, contract = IDropHandler_Methods {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
        }
        methods {
            virtual(0) fn OnDrop(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
        }
    }
}
