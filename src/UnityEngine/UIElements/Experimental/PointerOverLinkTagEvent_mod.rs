use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Experimental+PointerOverLinkTagEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Experimental", "PointerOverLinkTagEvent", feature = "UnityEngine+UIElements+Experimental+PointerOverLinkTagEvent")]
    class PointerOverLinkTagEvent: crate::UnityEngine::UIElements::PointerEventBase_1<__il::Gc<crate::UnityEngine::UIElements::Experimental::PointerOverLinkTagEvent>> {
        fields {
            pub _linkID_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _linkText_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(10) fn Dispatch(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            static fn GetPooled(evt: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>, linkID: __il::Gc<__il::Il2CppString>, linkText: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::UIElements::Experimental::PointerOverLinkTagEvent>;
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_linkID(value: __il::Gc<__il::Il2CppString>);
            inst fn set_linkText(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
