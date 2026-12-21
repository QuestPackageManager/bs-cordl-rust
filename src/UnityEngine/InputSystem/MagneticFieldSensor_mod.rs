use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+MagneticFieldSensor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "MagneticFieldSensor", feature = "UnityEngine+InputSystem+MagneticFieldSensor")]
    class MagneticFieldSensor: crate::UnityEngine::InputSystem::Sensor {
        fields {
            pub _magneticField_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
        }
        methods {
            virtual(13) fn FinishSetup();
            virtual(17) fn MakeCurrent();
            ctor fn New();
            virtual(19) fn OnRemoved();
            inst fn _ctor() = ".ctor";
            static fn get_current() -> __il::Gc<crate::UnityEngine::InputSystem::MagneticFieldSensor>;
            inst fn get_magneticField() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            static fn set_current(value: __il::Gc<crate::UnityEngine::InputSystem::MagneticFieldSensor>);
            inst fn set_magneticField(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
        }
    }
}
