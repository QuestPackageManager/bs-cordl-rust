use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LightSensor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "LightSensor", feature = "UnityEngine+InputSystem+LightSensor")]
    class LightSensor: crate::UnityEngine::InputSystem::Sensor {
        fields {
            pub _lightLevel_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
        }
        methods {
            virtual(13) fn FinishSetup();
            virtual(17) fn MakeCurrent();
            ctor fn New();
            virtual(19) fn OnRemoved();
            inst fn _ctor() = ".ctor";
            static fn get_current() -> __il::Gc<crate::UnityEngine::InputSystem::LightSensor>;
            inst fn get_lightLevel() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            static fn set_current(value: __il::Gc<crate::UnityEngine::InputSystem::LightSensor>);
            inst fn set_lightLevel(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
        }
    }
}
