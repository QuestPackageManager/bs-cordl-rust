use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Controls+IntegerControl")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Controls", "IntegerControl", feature = "UnityEngine+InputSystem+Controls+IntegerControl")]
    class IntegerControl: crate::UnityEngine::InputSystem::InputControl_1<i32> {
        methods {
            virtual(15) fn CalculateOptimizedControlDataType() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            ctor fn New();
            virtual(17) fn ReadUnprocessedValueFromState(statePtr: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(18) fn WriteValueIntoState(value: i32, statePtr: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
