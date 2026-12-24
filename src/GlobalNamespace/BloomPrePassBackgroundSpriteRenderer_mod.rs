use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassBackgroundSpriteRenderer")]
cordl_type! {
    #[il2cpp("", "BloomPrePassBackgroundSpriteRenderer", feature = "BloomPrePassBackgroundSpriteRenderer")]
    class BloomPrePassBackgroundSpriteRenderer: crate::GlobalNamespace::BloomPrePassBackgroundNonLightRendererCore, marker = UnityObject {
        fields {
            pub _spriteRenderer: __il::Gc<crate::UnityEngine::SpriteRenderer>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_renderer() -> __il::Gc<crate::UnityEngine::Renderer>;
        }
    }
}
