use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Controls+AxisControl")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Controls", "AxisControl", feature = "UnityEngine+InputSystem+Controls+AxisControl")]
    class AxisControl: crate::UnityEngine::InputSystem::InputControl_1<f32>, fields_at = 0x104 {
        fields {
            pub clamp: crate::UnityEngine::InputSystem::Controls::AxisControl_Clamp,
            pub clampMin: f32,
            pub clampMax: f32,
            pub clampConstant: f32,
            pub invert: bool,
            pub normalize: bool,
            pub normalizeMin: f32,
            pub normalizeMax: f32,
            pub normalizeZero: f32,
            pub scale: bool,
            pub scaleFactor: f32,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Controls+AxisControl+Clamp")]
            pub Clamp = crate::UnityEngine::InputSystem::Controls::AxisControl_Clamp;
        }
        methods {
            virtual(15) fn CalculateOptimizedControlDataType() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            virtual(12) fn CompareValue(firstStatePtr: __il::Gc<__il::Il2CppObject>, secondStatePtr: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(6) fn EvaluateMagnitude_Il2CppObject0(statePtr: __il::Gc<__il::Il2CppObject>) -> f32 = "EvaluateMagnitude";
            inst fn EvaluateMagnitude_f32_1(value: f32) -> f32 = "EvaluateMagnitude";
            virtual(13) fn FinishSetup();
            ctor fn New();
            inst fn Preprocess(value: f32) -> f32;
            virtual(17) fn ReadUnprocessedValueFromState(statePtr: __il::Gc<__il::Il2CppObject>) -> f32;
            inst fn Unpreprocess(value: f32) -> f32;
            virtual(18) fn WriteValueIntoState(value: f32, statePtr: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Controls+AxisControl+Clamp")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Controls", "AxisControl/Clamp")]
    enum AxisControl_Clamp: i32 {
        AfterNormalize = 2i32,
        BeforeNormalize = 1i32,
        None = 0i32,
        ToConstantBeforeNormalize = 3i32,
    }
}
