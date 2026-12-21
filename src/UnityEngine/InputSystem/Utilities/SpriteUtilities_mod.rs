use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+SpriteUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "SpriteUtilities", feature = "UnityEngine+InputSystem+Utilities+SpriteUtilities")]
    class SpriteUtilities: __il::Il2CppObject {
        methods {
            static fn CreateCircleSprite(radius: i32, colour: crate::UnityEngine::Color32) -> __il::Gc<crate::UnityEngine::Sprite>;
        }
    }
}
