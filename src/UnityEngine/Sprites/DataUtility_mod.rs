use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Sprites+DataUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.Sprites", "DataUtility", feature = "UnityEngine+Sprites+DataUtility")]
    class DataUtility: __il::Il2CppObject {
        methods {
            static fn GetInnerUV(sprite: __il::Gc<crate::UnityEngine::Sprite>) -> crate::UnityEngine::Vector4;
            static fn GetMinSize(sprite: __il::Gc<crate::UnityEngine::Sprite>) -> crate::UnityEngine::Vector2;
            static fn GetOuterUV(sprite: __il::Gc<crate::UnityEngine::Sprite>) -> crate::UnityEngine::Vector4;
            static fn GetPadding(sprite: __il::Gc<crate::UnityEngine::Sprite>) -> crate::UnityEngine::Vector4;
        }
    }
}
