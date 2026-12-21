use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextEventHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextEventHandler", feature = "UnityEngine+UIElements+TextEventHandler")]
    class TextEventHandler: __il::Il2CppObject {
        fields {
            pub m_TextElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>,
            pub m_LinkTagOnPointerDown: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::PointerDownEvent>>>,
            pub m_LinkTagOnPointerUp: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>>>,
            pub m_LinkTagOnPointerMove: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>>>,
            pub m_LinkTagOnPointerOut: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::PointerOutEvent>>>,
            pub m_ATagOnPointerUp: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>>>,
            pub m_ATagOnPointerMove: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>>>,
            pub m_ATagOnPointerOver: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::PointerOverEvent>>>,
            pub m_ATagOnPointerOut: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::PointerOutEvent>>>,
            pub isOverridingCursor: bool,
            pub currentLinkIDHash: i32,
            pub hasLinkTag: bool,
            pub hasATag: bool,
        }
        methods {
            inst fn ATagOnPointerMove(pme: __il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>);
            inst fn ATagOnPointerOut(evt: __il::Gc<crate::UnityEngine::UIElements::PointerOutEvent>);
            inst fn ATagOnPointerOver(_cordl__: __il::Gc<crate::UnityEngine::UIElements::PointerOverEvent>);
            inst fn ATagOnPointerUp(pue: __il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>);
            inst fn AllocateATagCallbacks();
            inst fn AllocateLinkCallbacks();
            inst fn HandleATag();
            inst fn HandleLinkAndATagCallbacks();
            inst fn HandleLinkTag();
            inst fn HasAllocatedATagCallbacks() -> bool;
            inst fn HasAllocatedLinkCallbacks() -> bool;
            inst fn LinkTagOnPointerDown(pde: __il::Gc<crate::UnityEngine::UIElements::PointerDownEvent>);
            inst fn LinkTagOnPointerMove(pme: __il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>);
            inst fn LinkTagOnPointerOut(poe: __il::Gc<crate::UnityEngine::UIElements::PointerOutEvent>);
            inst fn LinkTagOnPointerUp(pue: __il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>);
            ctor fn New(textElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>);
            inst fn OnDestroy();
            inst fn _ctor(textElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>) = ".ctor";
            inst fn get_textInfo() -> __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>;
        }
    }
}
