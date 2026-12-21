use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Controls+DoubleControl")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Controls", "DoubleControl", feature = "UnityEngine+InputSystem+Controls+DoubleControl")]
    class DoubleControl: crate::UnityEngine::InputSystem::InputControl_1<f64> {
        methods {
            ctor fn New();
            virtual(17) fn ReadUnprocessedValueFromState(statePtr: __il::Gc<__il::Il2CppObject>) -> f64;
            virtual(18) fn WriteValueIntoState(value: f64, statePtr: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
