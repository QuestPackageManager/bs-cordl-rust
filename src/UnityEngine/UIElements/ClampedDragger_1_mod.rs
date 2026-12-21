use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ClampedDragger_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ClampedDragger`1", feature = "UnityEngine+UIElements+ClampedDragger_1")]
    class ClampedDragger_1<T>: crate::UnityEngine::UIElements::Clickable {
        fields {
            pub dragging: __il::Gc<crate::System::Action>,
            pub draggingEnded: __il::Gc<crate::System::Action>,
            pub _dragDirection_k__BackingField: crate::UnityEngine::UIElements::ClampedDragger_1_DragDirection<T>,
            pub _slider_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::BaseSlider_1<T>>,
            pub _startMousePosition_k__BackingField: crate::UnityEngine::Vector2,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+ClampedDragger_1+DragDirection")]
            pub DragDirection = crate::UnityEngine::UIElements::ClampedDragger_1_DragDirection<T>;
        }
        methods {
            ctor fn New(slider: __il::Gc<crate::UnityEngine::UIElements::BaseSlider_1<T>>, clickHandler: __il::Gc<crate::System::Action>, dragHandler: __il::Gc<crate::System::Action>);
            virtual(8) fn ProcessDownEvent(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, localPosition: crate::UnityEngine::Vector2, pointerId: i32);
            virtual(9) fn ProcessMoveEvent(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, localPosition: crate::UnityEngine::Vector2);
            virtual(10) fn ProcessUpEvent(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, localPosition: crate::UnityEngine::Vector2, pointerId: i32);
            inst fn _ctor(slider: __il::Gc<crate::UnityEngine::UIElements::BaseSlider_1<T>>, clickHandler: __il::Gc<crate::System::Action>, dragHandler: __il::Gc<crate::System::Action>) = ".ctor";
            inst fn add_dragging(value: __il::Gc<crate::System::Action>);
            inst fn add_draggingEnded(value: __il::Gc<crate::System::Action>);
            inst fn get_delta() -> crate::UnityEngine::Vector2;
            inst fn get_dragDirection() -> crate::UnityEngine::UIElements::ClampedDragger_1_DragDirection<T>;
            inst fn get_startMousePosition() -> crate::UnityEngine::Vector2;
            inst fn remove_dragging(value: __il::Gc<crate::System::Action>);
            inst fn remove_draggingEnded(value: __il::Gc<crate::System::Action>);
            inst fn set_dragDirection(value: crate::UnityEngine::UIElements::ClampedDragger_1_DragDirection<T>);
            inst fn set_slider(value: __il::Gc<crate::UnityEngine::UIElements::BaseSlider_1<T>>);
            inst fn set_startMousePosition(value: crate::UnityEngine::Vector2);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ClampedDragger_1+DragDirection")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ClampedDragger`1/DragDirection")]
    enum ClampedDragger_1_DragDirection<T>: i32 {
        Free = 4i32,
        HighToLow = 2i32,
        LowToHigh = 1i32,
        None = 0i32,
    }
}
