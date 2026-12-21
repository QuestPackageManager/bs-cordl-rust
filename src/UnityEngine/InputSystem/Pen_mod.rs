use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Pen")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "Pen", feature = "UnityEngine+InputSystem+Pen")]
    class Pen: crate::UnityEngine::InputSystem::Pointer {
        fields {
            pub _tip_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _eraser_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _firstBarrelButton_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _secondBarrelButton_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _thirdBarrelButton_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _fourthBarrelButton_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _inRange_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _tilt_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>,
            pub _twist_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
        }
        methods {
            virtual(13) fn FinishSetup();
            virtual(17) fn MakeCurrent();
            ctor fn New();
            virtual(19) fn OnRemoved();
            inst fn _ctor() = ".ctor";
            inst fn get_Item(button: crate::UnityEngine::InputSystem::PenButton) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            static fn get_current() -> __il::Gc<crate::UnityEngine::InputSystem::Pen>;
            inst fn get_eraser() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_firstBarrelButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_fourthBarrelButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_inRange() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_secondBarrelButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_thirdBarrelButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_tilt() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>;
            inst fn get_tip() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_twist() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            static fn set_current(value: __il::Gc<crate::UnityEngine::InputSystem::Pen>);
            inst fn set_eraser(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_firstBarrelButton(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_fourthBarrelButton(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_inRange(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_secondBarrelButton(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_thirdBarrelButton(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_tilt(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>);
            inst fn set_tip(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_twist(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
        }
    }
}
