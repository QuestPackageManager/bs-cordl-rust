use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+GravitySensor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "GravitySensor", feature = "UnityEngine+InputSystem+GravitySensor")]
    class GravitySensor: crate::UnityEngine::InputSystem::Sensor {
        fields {
            pub _gravity_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
        }
        methods {
            virtual(13) fn FinishSetup();
            virtual(17) fn MakeCurrent();
            ctor fn New();
            virtual(19) fn OnRemoved();
            inst fn _ctor() = ".ctor";
            static fn get_current() -> __il::Gc<crate::UnityEngine::InputSystem::GravitySensor>;
            inst fn get_gravity() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            static fn set_current(value: __il::Gc<crate::UnityEngine::InputSystem::GravitySensor>);
            inst fn set_gravity(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
        }
    }
}
