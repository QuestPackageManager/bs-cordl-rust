use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TextureEffectSO")]
cordl_type! {
    #[il2cpp("", "TextureEffectSO", feature = "TextureEffectSO")]
    class TextureEffectSO: crate::GlobalNamespace::PersistentScriptableObject {
        methods {
            ctor fn New();
            virtual(5) fn Render(src: __il::Gc<crate::UnityEngine::RenderTexture>, dest: __il::Gc<crate::UnityEngine::RenderTexture>);
            inst fn _ctor() = ".ctor";
        }
    }
}
