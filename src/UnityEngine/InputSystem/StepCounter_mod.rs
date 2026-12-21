use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+StepCounter")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "StepCounter", feature = "UnityEngine+InputSystem+StepCounter")]
    class StepCounter: crate::UnityEngine::InputSystem::Sensor {
        fields {
            pub _stepCounter_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>,
        }
        methods {
            virtual(13) fn FinishSetup();
            virtual(17) fn MakeCurrent();
            ctor fn New();
            virtual(19) fn OnRemoved();
            inst fn _ctor() = ".ctor";
            static fn get_current() -> __il::Gc<crate::UnityEngine::InputSystem::StepCounter>;
            inst fn get_stepCounter() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>;
            static fn set_current(value: __il::Gc<crate::UnityEngine::InputSystem::StepCounter>);
            inst fn set_stepCounter(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>);
        }
    }
}
