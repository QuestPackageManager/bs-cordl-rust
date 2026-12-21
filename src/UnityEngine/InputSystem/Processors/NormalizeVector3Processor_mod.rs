use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Processors+NormalizeVector3Processor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Processors", "NormalizeVector3Processor", feature = "UnityEngine+InputSystem+Processors+NormalizeVector3Processor")]
    class NormalizeVector3Processor: crate::UnityEngine::InputSystem::InputProcessor_1<crate::UnityEngine::Vector3> {
        methods {
            ctor fn New();
            virtual(7) fn Process(value: crate::UnityEngine::Vector3, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> crate::UnityEngine::Vector3;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
