use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MouseLeaveWindowEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MouseLeaveWindowEvent", feature = "UnityEngine+UIElements+MouseLeaveWindowEvent")]
    class MouseLeaveWindowEvent: crate::UnityEngine::UIElements::MouseEventBase_1<__il::Gc<crate::UnityEngine::UIElements::MouseLeaveWindowEvent>> {
        methods {
            virtual(10) fn Dispatch(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            static fn GetPooled(systemEvent: __il::Gc<crate::UnityEngine::Event>) -> __il::Gc<crate::UnityEngine::UIElements::MouseLeaveWindowEvent>;
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            virtual(9) fn PostDispatch(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            inst fn _ctor() = ".ctor";
        }
    }
}
