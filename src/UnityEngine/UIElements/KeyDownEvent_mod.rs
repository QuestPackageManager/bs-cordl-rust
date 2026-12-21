use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+KeyDownEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "KeyDownEvent", feature = "UnityEngine+UIElements+KeyDownEvent")]
    class KeyDownEvent: crate::UnityEngine::UIElements::KeyboardEventBase_1<__il::Gc<crate::UnityEngine::UIElements::KeyDownEvent>> {
        methods {
            inst fn GetEquivalentImguiEvent(outImguiEvent: __il::Gc<crate::UnityEngine::Event>);
            ctor fn New();
            virtual(9) fn PostDispatch(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            inst fn SendEquivalentNavigationEventIfAny(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            inst fn _ctor() = ".ctor";
        }
    }
}
