use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XR+BoneControl")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XR", "BoneControl", feature = "UnityEngine+InputSystem+XR+BoneControl")]
    class BoneControl: crate::UnityEngine::InputSystem::InputControl_1<crate::UnityEngine::InputSystem::XR::Bone> {
        fields {
            pub _parentBoneIndex_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>,
            pub _position_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _rotation_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>,
        }
        methods {
            virtual(13) fn FinishSetup();
            ctor fn New();
            virtual(17) fn ReadUnprocessedValueFromState(statePtr: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::InputSystem::XR::Bone;
            virtual(18) fn WriteValueIntoState(value: crate::UnityEngine::InputSystem::XR::Bone, statePtr: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_parentBoneIndex() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>;
            inst fn get_position() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_rotation() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>;
            inst fn set_parentBoneIndex(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>);
            inst fn set_position(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_rotation(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>);
        }
    }
}
