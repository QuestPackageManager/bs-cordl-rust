use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElementFocusChangeTarget")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElementFocusChangeTarget", feature = "UnityEngine+UIElements+VisualElementFocusChangeTarget")]
    class VisualElementFocusChangeTarget: crate::UnityEngine::UIElements::FocusChangeDirection {
        fields {
            pub _target_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::Focusable>,
        }
        methods {
            virtual(6) fn ApplyTo(focusController: __il::Gc<crate::UnityEngine::UIElements::FocusController>, f: __il::Gc<crate::UnityEngine::UIElements::Focusable>);
            virtual(5) fn Dispose();
            static fn GetPooled(target: __il::Gc<crate::UnityEngine::UIElements::Focusable>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElementFocusChangeTarget>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_target() -> __il::Gc<crate::UnityEngine::UIElements::Focusable>;
            inst fn set_target(value: __il::Gc<crate::UnityEngine::UIElements::Focusable>);
        }
    }
}
