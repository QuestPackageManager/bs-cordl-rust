use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Experimental+PointerOutLinkTagEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Experimental", "PointerOutLinkTagEvent", feature = "UnityEngine+UIElements+Experimental+PointerOutLinkTagEvent")]
    class PointerOutLinkTagEvent: crate::UnityEngine::UIElements::PointerEventBase_1<__il::Gc<crate::UnityEngine::UIElements::Experimental::PointerOutLinkTagEvent>> {
        methods {
            virtual(10) fn Dispatch(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            static fn GetPooled(evt: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>, linkID: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::UIElements::Experimental::PointerOutLinkTagEvent>;
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
