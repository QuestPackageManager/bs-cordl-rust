use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Processors+InvertVector3Processor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Processors", "InvertVector3Processor", feature = "UnityEngine+InputSystem+Processors+InvertVector3Processor")]
    class InvertVector3Processor: crate::UnityEngine::InputSystem::InputProcessor_1<crate::UnityEngine::Vector3> {
        fields {
            pub invertX: bool,
            pub invertY: bool,
            pub invertZ: bool,
        }
        methods {
            ctor fn New();
            virtual(7) fn Process(value: crate::UnityEngine::Vector3, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> crate::UnityEngine::Vector3;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
