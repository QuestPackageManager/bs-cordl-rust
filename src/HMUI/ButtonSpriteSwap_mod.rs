use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ButtonSpriteSwap")]
cordl_type! {
    #[il2cpp("HMUI", "ButtonSpriteSwap", feature = "HMUI+ButtonSpriteSwap")]
    class ButtonSpriteSwap: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _normalStateSprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub _highlightStateSprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub _pressedStateSprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub _disabledStateSprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub _button: __il::Gc<crate::HMUI::NoTransitionsButton>,
            pub _images: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UI::Image>>>,
            pub _didStart: bool,
        }
        methods {
            inst fn Awake();
            virtual(5) fn HandleButtonSelectionStateDidChange(state: crate::HMUI::NoTransitionsButton_SelectionState);
            ctor fn New();
            inst fn OnDestroy();
            virtual(4) fn OnEnable();
            inst fn RefreshVisualState();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
