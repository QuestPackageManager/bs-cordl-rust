use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+AmbientTemperatureSensor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "AmbientTemperatureSensor", feature = "UnityEngine+InputSystem+AmbientTemperatureSensor")]
    class AmbientTemperatureSensor: crate::UnityEngine::InputSystem::Sensor {
        fields {
            pub _ambientTemperature_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
        }
        methods {
            virtual(13) fn FinishSetup();
            virtual(17) fn MakeCurrent();
            ctor fn New();
            virtual(19) fn OnRemoved();
            inst fn _ctor() = ".ctor";
            inst fn get_ambientTemperature() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            static fn get_current() -> __il::Gc<crate::UnityEngine::InputSystem::AmbientTemperatureSensor>;
            inst fn set_ambientTemperature(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
            static fn set_current(value: __il::Gc<crate::UnityEngine::InputSystem::AmbientTemperatureSensor>);
        }
    }
}
