use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ConditionalSpriteSwitcher")]
cordl_type! {
    #[il2cpp("", "ConditionalSpriteSwitcher", feature = "ConditionalSpriteSwitcher")]
    class ConditionalSpriteSwitcher: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _sprite0: __il::Gc<crate::UnityEngine::Sprite>,
            pub _material0: __il::Gc<crate::UnityEngine::Material>,
            pub _sprite1: __il::Gc<crate::UnityEngine::Sprite>,
            pub _material1: __il::Gc<crate::UnityEngine::Material>,
            pub _value: __il::Gc<crate::GlobalNamespace::BoolSO>,
            pub _spriteRenderer: __il::Gc<crate::UnityEngine::SpriteRenderer>,
        }
        methods {
            inst fn Apply();
            inst fn Awake();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_falseSprite() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_trueSprite() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn set_falseSprite(value: __il::Gc<crate::UnityEngine::Sprite>);
            inst fn set_trueSprite(value: __il::Gc<crate::UnityEngine::Sprite>);
        }
    }
}
