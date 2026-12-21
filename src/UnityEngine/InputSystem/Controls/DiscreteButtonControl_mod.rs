use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Controls+DiscreteButtonControl")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Controls", "DiscreteButtonControl", feature = "UnityEngine+InputSystem+Controls+DiscreteButtonControl")]
    class DiscreteButtonControl: crate::UnityEngine::InputSystem::Controls::ButtonControl {
        fields {
            pub minValue: i32,
            pub maxValue: i32,
            pub wrapAtValue: i32,
            pub nullValue: i32,
            pub writeMode: crate::UnityEngine::InputSystem::Controls::DiscreteButtonControl_WriteMode,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Controls+DiscreteButtonControl+WriteMode")]
            pub WriteMode = crate::UnityEngine::InputSystem::Controls::DiscreteButtonControl_WriteMode;
        }
        methods {
            virtual(13) fn FinishSetup();
            ctor fn New();
            virtual(17) fn ReadUnprocessedValueFromState(statePtr: __il::Gc<__il::Il2CppObject>) -> f32;
            virtual(18) fn WriteValueIntoState(value: f32, statePtr: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Controls+DiscreteButtonControl+WriteMode")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Controls", "DiscreteButtonControl/WriteMode")]
    enum DiscreteButtonControl_WriteMode: i32 {
        WriteDisabled = 0i32,
        WriteNullAndMaxValue = 1i32,
    }
}
