use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Controls+TouchPressControl")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Controls", "TouchPressControl", feature = "UnityEngine+InputSystem+Controls+TouchPressControl")]
    class TouchPressControl: crate::UnityEngine::InputSystem::Controls::ButtonControl {
        methods {
            virtual(13) fn FinishSetup();
            ctor fn New();
            virtual(17) fn ReadUnprocessedValueFromState(statePtr: __il::Gc<__il::Il2CppObject>) -> f32;
            virtual(18) fn WriteValueIntoState(value: f32, statePtr: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
