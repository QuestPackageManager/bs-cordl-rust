use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SpriteSwapTransitionSO")]
cordl_type! {
    #[il2cpp("", "SpriteSwapTransitionSO", feature = "SpriteSwapTransitionSO")]
    class SpriteSwapTransitionSO: crate::GlobalNamespace::BaseTransitionSO, marker = UnityObject {
        fields {
            pub _normalSprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub _highlightedSprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub _pressedSprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub _disabledSprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub _selectedSprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub _selectedAndHighlightedSprite: __il::Gc<crate::UnityEngine::Sprite>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_disabledSprite() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_highlightedSprite() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_normalSprite() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_pressedSprite() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_selectedAndHighlightedSprite() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_selectedSprite() -> __il::Gc<crate::UnityEngine::Sprite>;
        }
    }
}
