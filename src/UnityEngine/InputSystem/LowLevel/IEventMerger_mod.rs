use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+IEventMerger")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "IEventMerger", feature = "UnityEngine+InputSystem+LowLevel+IEventMerger")]
    interface IEventMerger, contract = IEventMerger_Methods {
        methods {
            virtual(0) fn MergeForward(currentEventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, nextEventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> bool;
        }
    }
}
