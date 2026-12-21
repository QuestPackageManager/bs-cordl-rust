use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+UI+NavigationModel")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.UI", "NavigationModel", feature = "UnityEngine+InputSystem+UI+NavigationModel")]
    struct NavigationModel {
        fields {
            pub _cordl_move: crate::UnityEngine::Vector2,
            pub consecutiveMoveCount: i32,
            pub lastMoveDirection: crate::UnityEngine::EventSystems::MoveDirection,
            pub lastMoveTime: f32,
            pub eventData: __il::Gc<crate::UnityEngine::EventSystems::AxisEventData>,
            pub device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>,
        }
        methods {
            inst fn Reset();
        }
    }
}
