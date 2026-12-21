use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Processors+InvertVector2Processor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Processors", "InvertVector2Processor", feature = "UnityEngine+InputSystem+Processors+InvertVector2Processor")]
    class InvertVector2Processor: crate::UnityEngine::InputSystem::InputProcessor_1<crate::UnityEngine::Vector2> {
        fields {
            pub invertX: bool,
            pub invertY: bool,
        }
        methods {
            ctor fn New();
            virtual(7) fn Process(value: crate::UnityEngine::Vector2, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> crate::UnityEngine::Vector2;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
