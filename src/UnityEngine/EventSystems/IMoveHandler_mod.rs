use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+IMoveHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "IMoveHandler", feature = "UnityEngine+EventSystems+IMoveHandler")]
    interface IMoveHandler, contract = IMoveHandler_Methods {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
        }
        methods {
            virtual(0) fn OnMove(eventData: __il::Gc<crate::UnityEngine::EventSystems::AxisEventData>);
        }
    }
}
