use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IVisualElementScheduledItem")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IVisualElementScheduledItem", feature = "UnityEngine+UIElements+IVisualElementScheduledItem")]
    interface IVisualElementScheduledItem, contract = IVisualElementScheduledItem_Methods {
        methods {
            virtual(5) fn Every(intervalMs: i64) -> __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>;
            virtual(3) fn ExecuteLater(delayMs: i64);
            virtual(2) fn Pause();
            virtual(1) fn Resume();
            virtual(4) fn StartingIn(delayMs: i64) -> __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>;
            virtual(6) fn Until(stopCondition: __il::Gc<crate::System::Func_1<bool>>) -> __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>;
            virtual(0) fn get_isActive() -> bool;
        }
    }
}
