use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XR+PoseControl")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XR", "PoseControl", feature = "UnityEngine+InputSystem+XR+PoseControl")]
    class PoseControl: crate::UnityEngine::InputSystem::InputControl_1<crate::UnityEngine::InputSystem::XR::PoseState> {
        fields {
            pub _isTracked_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _trackingState_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>,
            pub _position_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _rotation_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>,
            pub _velocity_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _angularVelocity_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
        }
        methods {
            virtual(15) fn CalculateOptimizedControlDataType() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            virtual(13) fn FinishSetup();
            ctor fn New();
            virtual(17) fn ReadUnprocessedValueFromState(statePtr: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::InputSystem::XR::PoseState;
            virtual(18) fn WriteValueIntoState(value: crate::UnityEngine::InputSystem::XR::PoseState, statePtr: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_angularVelocity() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_isTracked() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_position() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_rotation() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>;
            inst fn get_trackingState() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>;
            inst fn get_velocity() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn set_angularVelocity(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_isTracked(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_position(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_rotation(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>);
            inst fn set_trackingState(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>);
            inst fn set_velocity(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
        }
    }
}
