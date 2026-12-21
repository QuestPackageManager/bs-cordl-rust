use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ATGTextEventHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ATGTextEventHandler", feature = "UnityEngine+UIElements+ATGTextEventHandler")]
    class ATGTextEventHandler: __il::Il2CppObject {
        fields {
            pub m_TextElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>,
            pub m_LinkTagOnPointerDown: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::PointerDownEvent>>>,
            pub m_LinkTagOnPointerUp: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>>>,
            pub m_LinkTagOnPointerMove: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>>>,
            pub m_LinkTagOnPointerOut: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::PointerOutEvent>>>,
            pub m_HyperlinkOnPointerUp: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>>>,
            pub m_HyperlinkOnPointerMove: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>>>,
            pub m_HyperlinkOnPointerOver: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::PointerOverEvent>>>,
            pub m_HyperlinkOnPointerOut: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::PointerOutEvent>>>,
            pub isOverridingCursor: bool,
            pub currentLinkIDHash: i32,
        }
        methods {
            inst fn AllocateHyperlinkCallbacks();
            inst fn AllocateLinkCallbacks();
            inst fn EnsureTextGenerationInfoIsValid();
            inst fn HasAllocatedHyperlinkCallbacks() -> bool;
            inst fn HasAllocatedLinkCallbacks() -> bool;
            inst fn HyperlinkOnPointerMove(pme: __il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>);
            inst fn HyperlinkOnPointerOut(evt: __il::Gc<crate::UnityEngine::UIElements::PointerOutEvent>);
            inst fn HyperlinkOnPointerOver(_cordl__: __il::Gc<crate::UnityEngine::UIElements::PointerOverEvent>);
            inst fn HyperlinkOnPointerUp(pue: __il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>);
            static fn IsComplexHyperLink(link: __il::Gc<__il::Il2CppString>, hyperLinkData: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>>) -> bool;
            inst fn LinkTagOnPointerDown(pde: __il::Gc<crate::UnityEngine::UIElements::PointerDownEvent>);
            inst fn LinkTagOnPointerMove(pme: __il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>);
            inst fn LinkTagOnPointerOut(poe: __il::Gc<crate::UnityEngine::UIElements::PointerOutEvent>);
            inst fn LinkTagOnPointerUp(pue: __il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>);
            ctor fn New(textElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>);
            inst fn OnDestroy();
            inst fn RegisterHyperlinkCallbacks();
            inst fn RegisterLinkTagCallbacks();
            inst fn UnRegisterHyperlinkCallbacks();
            inst fn UnRegisterLinkTagCallbacks();
            inst fn _ctor(textElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>) = ".ctor";
        }
    }
}
