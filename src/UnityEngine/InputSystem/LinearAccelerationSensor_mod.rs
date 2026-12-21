use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LinearAccelerationSensor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "LinearAccelerationSensor", feature = "UnityEngine+InputSystem+LinearAccelerationSensor")]
    class LinearAccelerationSensor: crate::UnityEngine::InputSystem::Sensor {
        fields {
            pub _acceleration_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
        }
        methods {
            virtual(13) fn FinishSetup();
            virtual(17) fn MakeCurrent();
            ctor fn New();
            virtual(19) fn OnRemoved();
            inst fn _ctor() = ".ctor";
            inst fn get_acceleration() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            static fn get_current() -> __il::Gc<crate::UnityEngine::InputSystem::LinearAccelerationSensor>;
            inst fn set_acceleration(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            static fn set_current(value: __il::Gc<crate::UnityEngine::InputSystem::LinearAccelerationSensor>);
        }
    }
}
