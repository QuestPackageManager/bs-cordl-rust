use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Controls+DeltaControl")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Controls", "DeltaControl", feature = "UnityEngine+InputSystem+Controls+DeltaControl")]
    class DeltaControl: crate::UnityEngine::InputSystem::Controls::Vector2Control {
        fields {
            pub _up_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
            pub _down_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
            pub _left_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
            pub _right_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
        }
        methods {
            virtual(13) fn FinishSetup();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_down() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn get_left() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn get_right() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn get_up() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn set_down(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
            inst fn set_left(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
            inst fn set_right(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
            inst fn set_up(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
        }
    }
}
