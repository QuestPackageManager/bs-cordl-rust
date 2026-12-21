use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Processors+AxisDeadzoneProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Processors", "AxisDeadzoneProcessor", feature = "UnityEngine+InputSystem+Processors+AxisDeadzoneProcessor")]
    class AxisDeadzoneProcessor: crate::UnityEngine::InputSystem::InputProcessor_1<f32> {
        fields {
            pub min: f32,
            pub max: f32,
        }
        methods {
            ctor fn New();
            virtual(7) fn Process(value: f32, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> f32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_maxOrDefault() -> f32;
            inst fn get_minOrDefault() -> f32;
        }
    }
}
