use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+ProximitySensor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "ProximitySensor", feature = "UnityEngine+InputSystem+ProximitySensor")]
    class ProximitySensor: crate::UnityEngine::InputSystem::Sensor {
        fields {
            pub _distance_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
        }
        methods {
            virtual(13) fn FinishSetup();
            virtual(17) fn MakeCurrent();
            ctor fn New();
            virtual(19) fn OnRemoved();
            inst fn _ctor() = ".ctor";
            static fn get_current() -> __il::Gc<crate::UnityEngine::InputSystem::ProximitySensor>;
            inst fn get_distance() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            static fn set_current(value: __il::Gc<crate::UnityEngine::InputSystem::ProximitySensor>);
            inst fn set_distance(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
        }
    }
}
