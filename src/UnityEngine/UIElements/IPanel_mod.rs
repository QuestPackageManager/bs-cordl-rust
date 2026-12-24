use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IPanel")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IPanel", feature = "UnityEngine+UIElements+IPanel")]
    interface IPanel, contract = IPanel_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(2) fn get_contextType() -> crate::UnityEngine::UIElements::ContextType;
            virtual(1) fn get_dispatcher() -> __il::Gc<crate::UnityEngine::UIElements::EventDispatcher>;
            virtual(3) fn get_focusController() -> __il::Gc<crate::UnityEngine::UIElements::FocusController>;
            virtual(4) fn get_isDirty() -> bool;
            virtual(5) fn get_scaledPixelsPerPoint() -> f32;
            virtual(0) fn get_visualTree() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
        }
    }
}
