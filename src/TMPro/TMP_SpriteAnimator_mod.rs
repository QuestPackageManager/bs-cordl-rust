use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_SpriteAnimator")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_SpriteAnimator", feature = "TMPro+TMP_SpriteAnimator")]
    class TMP_SpriteAnimator: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_animations: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, bool>>,
            pub m_TextComponent: __il::Gc<crate::TMPro::TMP_Text>,
        }
        methods {
            inst fn Awake();
            inst fn DoSpriteAnimation(currentCharacter: i32, spriteAsset: __il::Gc<crate::TMPro::TMP_SpriteAsset>, start: i32, end: i32, framerate: i32);
            inst fn DoSpriteAnimationInternal(currentCharacter: i32, spriteAsset: __il::Gc<crate::TMPro::TMP_SpriteAsset>, start: i32, end: i32, framerate: i32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn StopAllAnimations();
            inst fn _ctor() = ".ctor";
        }
    }
}
