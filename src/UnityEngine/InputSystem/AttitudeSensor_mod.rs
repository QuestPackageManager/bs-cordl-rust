use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+AttitudeSensor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "AttitudeSensor", feature = "UnityEngine+InputSystem+AttitudeSensor")]
    class AttitudeSensor: crate::UnityEngine::InputSystem::Sensor {
        fields {
            pub _attitude_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>,
        }
        methods {
            virtual(13) fn FinishSetup();
            virtual(17) fn MakeCurrent();
            ctor fn New();
            virtual(19) fn OnRemoved();
            inst fn _ctor() = ".ctor";
            inst fn get_attitude() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>;
            static fn get_current() -> __il::Gc<crate::UnityEngine::InputSystem::AttitudeSensor>;
            inst fn set_attitude(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>);
            static fn set_current(value: __il::Gc<crate::UnityEngine::InputSystem::AttitudeSensor>);
        }
    }
}
