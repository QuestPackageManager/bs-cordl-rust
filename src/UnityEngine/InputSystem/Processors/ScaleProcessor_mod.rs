use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Processors+ScaleProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Processors", "ScaleProcessor", feature = "UnityEngine+InputSystem+Processors+ScaleProcessor")]
    class ScaleProcessor: crate::UnityEngine::InputSystem::InputProcessor_1<f32> {
        fields {
            pub factor: f32,
        }
        methods {
            ctor fn New();
            virtual(7) fn Process(value: f32, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> f32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
