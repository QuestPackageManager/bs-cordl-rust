use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+AxisEventData")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "AxisEventData", feature = "UnityEngine+EventSystems+AxisEventData")]
    class AxisEventData: crate::UnityEngine::EventSystems::BaseEventData {
        fields {
            pub _moveVector_k__BackingField: crate::UnityEngine::Vector2,
            pub _moveDir_k__BackingField: crate::UnityEngine::EventSystems::MoveDirection,
        }
        methods {
            ctor fn New(eventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>);
            inst fn _ctor(eventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>) = ".ctor";
            inst fn get_moveDir() -> crate::UnityEngine::EventSystems::MoveDirection;
            inst fn get_moveVector() -> crate::UnityEngine::Vector2;
            inst fn set_moveDir(value: crate::UnityEngine::EventSystems::MoveDirection);
            inst fn set_moveVector(value: crate::UnityEngine::Vector2);
        }
    }
}
