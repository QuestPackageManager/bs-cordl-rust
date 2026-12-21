use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+HumiditySensor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "HumiditySensor", feature = "UnityEngine+InputSystem+HumiditySensor")]
    class HumiditySensor: crate::UnityEngine::InputSystem::Sensor {
        fields {
            pub _relativeHumidity_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
        }
        methods {
            virtual(13) fn FinishSetup();
            virtual(17) fn MakeCurrent();
            ctor fn New();
            virtual(19) fn OnRemoved();
            inst fn _ctor() = ".ctor";
            static fn get_current() -> __il::Gc<crate::UnityEngine::InputSystem::HumiditySensor>;
            inst fn get_relativeHumidity() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            static fn set_current(value: __il::Gc<crate::UnityEngine::InputSystem::HumiditySensor>);
            inst fn set_relativeHumidity(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
        }
    }
}
