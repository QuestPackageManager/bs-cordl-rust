use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PointerMoveEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerMoveEvent", feature = "UnityEngine+UIElements+PointerMoveEvent")]
    class PointerMoveEvent: crate::UnityEngine::UIElements::PointerEventBase_1<__il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>>, fields_at = 0x114 {
        fields {
            pub _isHandledByDraggable_k__BackingField: bool,
        }
        methods {
            virtual(10) fn Dispatch(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            virtual(45) fn GetPooledCompatibilityMouseEvent() -> __il::Gc<crate::UnityEngine::UIElements::IMouseEvent>;
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            virtual(9) fn PostDispatch(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            virtual(7) fn PreDispatch(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            inst fn _ctor() = ".ctor";
            inst fn get_isHandledByDraggable() -> bool;
            inst fn get_isPointerDown() -> bool;
            inst fn get_isPointerUp() -> bool;
            inst fn set_isHandledByDraggable(value: bool);
        }
    }
}
