use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextSelectingManipulator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextSelectingManipulator", feature = "UnityEngine+UIElements+TextSelectingManipulator")]
    class TextSelectingManipulator: __il::Il2CppObject {
        fields {
            pub m_SelectingUtilities: __il::Gc<crate::UnityEngine::TextSelectingUtilities>,
            pub selectAllOnMouseUp: bool,
            pub m_TextElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>,
            pub m_ClickStartPosition: crate::UnityEngine::Vector2,
            pub m_Dragged: bool,
            pub m_IsClicking: bool,
            pub m_ConsecutiveMouseDownCount: i32,
            pub m_LastMouseDownTimeStamp: i64,
            pub m_ImguiEvent: __il::Gc<crate::UnityEngine::Event>,
        }
        consts {
            k_DragThresholdSqr: i32 = 16i32;
        }
        methods {
            inst fn HandleEventBubbleUp(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn HasFocus() -> bool;
            inst fn HasSelection() -> bool;
            inst fn MoveDistanceQualifiesForDrag(start: crate::UnityEngine::Vector2, current: crate::UnityEngine::Vector2) -> bool;
            ctor fn New(textElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>);
            inst fn OnBlurEvent();
            inst fn OnCursorIndexChange();
            inst fn OnExecuteCommandEvent(evt: __il::Gc<crate::UnityEngine::UIElements::ExecuteCommandEvent>);
            inst fn OnFocusEvent();
            inst fn OnKeyDown(evt: __il::Gc<crate::UnityEngine::UIElements::KeyDownEvent>);
            inst fn OnPointerDownEvent(evt: __il::Gc<crate::UnityEngine::UIElements::PointerDownEvent>);
            inst fn OnPointerMoveEvent(evt: __il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>);
            inst fn OnPointerUpEvent(evt: __il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>);
            inst fn OnRevealCursor();
            inst fn OnSelectIndexChange();
            inst fn OnValidateCommandEvent(evt: __il::Gc<crate::UnityEngine::UIElements::ValidateCommandEvent>);
            inst fn RevealCursor() -> bool;
            inst fn _ctor(textElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>) = ".ctor";
            inst fn get_cursorIndex() -> i32;
            inst fn get_isClicking() -> bool;
            inst fn get_selectIndex() -> i32;
            inst fn set_cursorIndex(value: i32);
            inst fn set_isClicking(value: bool);
            inst fn set_selectIndex(value: i32);
        }
    }
}
