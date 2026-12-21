use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+NavigationMoveEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "NavigationMoveEvent", feature = "UnityEngine+UIElements+NavigationMoveEvent")]
    class NavigationMoveEvent: crate::UnityEngine::UIElements::NavigationEventBase_1<__il::Gc<crate::UnityEngine::UIElements::NavigationMoveEvent>>, fields_at = 0x6c {
        fields {
            pub _direction_k__BackingField: crate::UnityEngine::UIElements::NavigationMoveEvent_Direction,
            pub _move_k__BackingField: crate::UnityEngine::Vector2,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+NavigationMoveEvent+Direction")]
            pub Direction = crate::UnityEngine::UIElements::NavigationMoveEvent_Direction;
        }
        methods {
            static fn DetermineMoveDirection(x: f32, y: f32, deadZone: f32) -> crate::UnityEngine::UIElements::NavigationMoveEvent_Direction;
            static fn GetPooled_NavigationMoveEvent_Direction_EventModifiers2(direction: crate::UnityEngine::UIElements::NavigationMoveEvent_Direction, modifiers: crate::UnityEngine::EventModifiers) -> __il::Gc<crate::UnityEngine::UIElements::NavigationMoveEvent> = "GetPooled";
            static fn GetPooled_NavigationMoveEvent_Direction_NavigationDeviceType_EventModifiers3(direction: crate::UnityEngine::UIElements::NavigationMoveEvent_Direction, deviceType: crate::UnityEngine::UIElements::NavigationDeviceType, modifiers: crate::UnityEngine::EventModifiers) -> __il::Gc<crate::UnityEngine::UIElements::NavigationMoveEvent> = "GetPooled";
            static fn GetPooled_Vector2_EventModifiers0(moveVector: crate::UnityEngine::Vector2, modifiers: crate::UnityEngine::EventModifiers) -> __il::Gc<crate::UnityEngine::UIElements::NavigationMoveEvent> = "GetPooled";
            static fn GetPooled_Vector2_NavigationDeviceType_EventModifiers1(moveVector: crate::UnityEngine::Vector2, deviceType: crate::UnityEngine::UIElements::NavigationDeviceType, modifiers: crate::UnityEngine::EventModifiers) -> __il::Gc<crate::UnityEngine::UIElements::NavigationMoveEvent> = "GetPooled";
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            virtual(9) fn PostDispatch(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            inst fn _ctor() = ".ctor";
            inst fn get_direction() -> crate::UnityEngine::UIElements::NavigationMoveEvent_Direction;
            inst fn set_direction(value: crate::UnityEngine::UIElements::NavigationMoveEvent_Direction);
            inst fn set_move(value: crate::UnityEngine::Vector2);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+NavigationMoveEvent+Direction")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "NavigationMoveEvent/Direction")]
    enum NavigationMoveEvent_Direction: i32 {
        Down = 4i32,
        Left = 1i32,
        Next = 5i32,
        None = 0i32,
        Previous = 6i32,
        Right = 3i32,
        Up = 2i32,
    }
}
