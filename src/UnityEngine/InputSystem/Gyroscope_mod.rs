use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Gyroscope")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "Gyroscope", feature = "UnityEngine+InputSystem+Gyroscope")]
    class Gyroscope: crate::UnityEngine::InputSystem::Sensor {
        fields {
            pub _angularVelocity_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
        }
        methods {
            virtual(13) fn FinishSetup();
            virtual(17) fn MakeCurrent();
            ctor fn New();
            virtual(19) fn OnRemoved();
            inst fn _ctor() = ".ctor";
            inst fn get_angularVelocity() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            static fn get_current() -> __il::Gc<crate::UnityEngine::InputSystem::Gyroscope>;
            inst fn set_angularVelocity(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            static fn set_current(value: __il::Gc<crate::UnityEngine::InputSystem::Gyroscope>);
        }
    }
}
