use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+HingeAngle")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "HingeAngle", feature = "UnityEngine+InputSystem+HingeAngle")]
    class HingeAngle: crate::UnityEngine::InputSystem::Sensor {
        fields {
            pub _angle_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
        }
        methods {
            virtual(13) fn FinishSetup();
            virtual(17) fn MakeCurrent();
            ctor fn New();
            virtual(19) fn OnRemoved();
            inst fn _ctor() = ".ctor";
            inst fn get_angle() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            static fn get_current() -> __il::Gc<crate::UnityEngine::InputSystem::HingeAngle>;
            inst fn set_angle(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
            static fn set_current(value: __il::Gc<crate::UnityEngine::InputSystem::HingeAngle>);
        }
    }
}
