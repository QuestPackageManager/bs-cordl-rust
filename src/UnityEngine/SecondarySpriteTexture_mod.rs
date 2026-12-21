use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SecondarySpriteTexture")]
cordl_type! {
    #[il2cpp("UnityEngine", "SecondarySpriteTexture", feature = "UnityEngine+SecondarySpriteTexture")]
    struct SecondarySpriteTexture {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub texture: __il::Gc<crate::UnityEngine::Texture2D>,
        }
    }
}
