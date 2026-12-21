use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Processors+CompensateRotationProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Processors", "CompensateRotationProcessor", feature = "UnityEngine+InputSystem+Processors+CompensateRotationProcessor")]
    class CompensateRotationProcessor: crate::UnityEngine::InputSystem::InputProcessor_1<crate::UnityEngine::Quaternion> {
        methods {
            ctor fn New();
            virtual(7) fn Process(value: crate::UnityEngine::Quaternion, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> crate::UnityEngine::Quaternion;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(6) fn get_cachingPolicy() -> crate::UnityEngine::InputSystem::InputProcessor_CachingPolicy;
        }
    }
}
