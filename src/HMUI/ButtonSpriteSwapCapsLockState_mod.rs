use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ButtonSpriteSwapCapsLockState")]
cordl_type! {
    #[il2cpp("HMUI", "ButtonSpriteSwapCapsLockState", feature = "HMUI+ButtonSpriteSwapCapsLockState")]
    class ButtonSpriteSwapCapsLockState: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _lowercaseSprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub _uppercaseOnceSprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub _uppercaseSprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub _lowercaseColor: crate::UnityEngine::Color,
            pub _uppercaseOnceColor: crate::UnityEngine::Color,
            pub _uppercaseColor: crate::UnityEngine::Color,
            pub _keyboard: __il::Gc<crate::HMUI::UIKeyboard>,
            pub _images: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UI::Image>>>,
        }
        methods {
            ctor fn New();
            inst fn OnCapsLockStateChanged(capsLockState: crate::HMUI::CapsLockState);
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn UpdateSprites(capsLockState: crate::HMUI::CapsLockState);
            inst fn _ctor() = ".ctor";
        }
    }
}
