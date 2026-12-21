use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Processors+NormalizeProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Processors", "NormalizeProcessor", feature = "UnityEngine+InputSystem+Processors+NormalizeProcessor")]
    class NormalizeProcessor: crate::UnityEngine::InputSystem::InputProcessor_1<f32> {
        fields {
            pub min: f32,
            pub max: f32,
            pub zero: f32,
        }
        methods {
            static fn Denormalize(value: f32, min: f32, max: f32, zero: f32) -> f32;
            ctor fn New();
            static fn Normalize(value: f32, min: f32, max: f32, zero: f32) -> f32;
            virtual(7) fn Process(value: f32, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> f32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
