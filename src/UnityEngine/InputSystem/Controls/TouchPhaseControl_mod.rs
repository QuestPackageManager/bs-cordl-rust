use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Controls+TouchPhaseControl")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Controls", "TouchPhaseControl", feature = "UnityEngine+InputSystem+Controls+TouchPhaseControl")]
    class TouchPhaseControl: crate::UnityEngine::InputSystem::InputControl_1<crate::UnityEngine::InputSystem::TouchPhase> {
        methods {
            ctor fn New();
            virtual(17) fn ReadUnprocessedValueFromState(statePtr: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::InputSystem::TouchPhase;
            virtual(18) fn WriteValueIntoState(value: crate::UnityEngine::InputSystem::TouchPhase, statePtr: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
