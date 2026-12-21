use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Controls+Vector3Control")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Controls", "Vector3Control", feature = "UnityEngine+InputSystem+Controls+Vector3Control")]
    class Vector3Control: crate::UnityEngine::InputSystem::InputControl_1<crate::UnityEngine::Vector3> {
        fields {
            pub _x_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
            pub _y_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
            pub _z_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
        }
        methods {
            virtual(15) fn CalculateOptimizedControlDataType() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            virtual(6) fn EvaluateMagnitude(statePtr: __il::Gc<__il::Il2CppObject>) -> f32;
            virtual(13) fn FinishSetup();
            ctor fn New();
            virtual(17) fn ReadUnprocessedValueFromState(statePtr: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::Vector3;
            virtual(18) fn WriteValueIntoState(value: crate::UnityEngine::Vector3, statePtr: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_x() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn get_y() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn get_z() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn set_x(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
            inst fn set_y(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
            inst fn set_z(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
        }
    }
}
