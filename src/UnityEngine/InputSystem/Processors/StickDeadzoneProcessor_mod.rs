use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Processors+StickDeadzoneProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Processors", "StickDeadzoneProcessor", feature = "UnityEngine+InputSystem+Processors+StickDeadzoneProcessor")]
    class StickDeadzoneProcessor: crate::UnityEngine::InputSystem::InputProcessor_1<crate::UnityEngine::Vector2> {
        fields {
            pub min: f32,
            pub max: f32,
        }
        methods {
            inst fn GetDeadZoneAdjustedValue(value: f32) -> f32;
            ctor fn New();
            virtual(7) fn Process(value: crate::UnityEngine::Vector2, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> crate::UnityEngine::Vector2;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_maxOrDefault() -> f32;
            inst fn get_minOrDefault() -> f32;
        }
    }
}
