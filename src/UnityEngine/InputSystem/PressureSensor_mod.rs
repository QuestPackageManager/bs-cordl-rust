use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+PressureSensor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "PressureSensor", feature = "UnityEngine+InputSystem+PressureSensor")]
    class PressureSensor: crate::UnityEngine::InputSystem::Sensor {
        fields {
            pub _atmosphericPressure_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
        }
        methods {
            virtual(13) fn FinishSetup();
            virtual(17) fn MakeCurrent();
            ctor fn New();
            virtual(19) fn OnRemoved();
            inst fn _ctor() = ".ctor";
            inst fn get_atmosphericPressure() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            static fn get_current() -> __il::Gc<crate::UnityEngine::InputSystem::PressureSensor>;
            inst fn set_atmosphericPressure(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
            static fn set_current(value: __il::Gc<crate::UnityEngine::InputSystem::PressureSensor>);
        }
    }
}
