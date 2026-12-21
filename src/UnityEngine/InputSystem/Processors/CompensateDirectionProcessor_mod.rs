use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Processors+CompensateDirectionProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Processors", "CompensateDirectionProcessor", feature = "UnityEngine+InputSystem+Processors+CompensateDirectionProcessor")]
    class CompensateDirectionProcessor: crate::UnityEngine::InputSystem::InputProcessor_1<crate::UnityEngine::Vector3> {
        methods {
            ctor fn New();
            virtual(7) fn Process(value: crate::UnityEngine::Vector3, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> crate::UnityEngine::Vector3;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(6) fn get_cachingPolicy() -> crate::UnityEngine::InputSystem::InputProcessor_CachingPolicy;
        }
    }
}
