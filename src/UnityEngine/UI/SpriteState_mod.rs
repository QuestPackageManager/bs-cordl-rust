use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+SpriteState")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "SpriteState", feature = "UnityEngine+UI+SpriteState")]
    struct SpriteState {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UI::SpriteState>,
        }
        fields {
            pub m_HighlightedSprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub m_PressedSprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub m_SelectedSprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub m_DisabledSprite: __il::Gc<crate::UnityEngine::Sprite>,
        }
        methods {
            inst fn Equals(other: crate::UnityEngine::UI::SpriteState) -> bool;
            inst fn get_disabledSprite() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_highlightedSprite() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_pressedSprite() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_selectedSprite() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn set_disabledSprite(value: __il::Gc<crate::UnityEngine::Sprite>);
            inst fn set_highlightedSprite(value: __il::Gc<crate::UnityEngine::Sprite>);
            inst fn set_pressedSprite(value: __il::Gc<crate::UnityEngine::Sprite>);
            inst fn set_selectedSprite(value: __il::Gc<crate::UnityEngine::Sprite>);
        }
    }
}
