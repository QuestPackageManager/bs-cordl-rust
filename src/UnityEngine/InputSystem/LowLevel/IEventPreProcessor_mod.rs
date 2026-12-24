use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+IEventPreProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "IEventPreProcessor", feature = "UnityEngine+InputSystem+LowLevel+IEventPreProcessor")]
    interface IEventPreProcessor, contract = IEventPreProcessor_Methods {
        methods {
            virtual(0) fn PreProcessEvent(currentEventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> bool;
        }
    }
}
