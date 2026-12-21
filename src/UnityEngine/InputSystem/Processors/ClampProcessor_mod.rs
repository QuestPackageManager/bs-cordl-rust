use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Processors+ClampProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Processors", "ClampProcessor", feature = "UnityEngine+InputSystem+Processors+ClampProcessor")]
    class ClampProcessor: crate::UnityEngine::InputSystem::InputProcessor_1<f32> {
        fields {
            pub min: f32,
            pub max: f32,
        }
        methods {
            ctor fn New();
            virtual(7) fn Process(value: f32, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> f32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
