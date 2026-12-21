use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+FontAssetFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "FontAssetFactory", feature = "UnityEngine+TextCore+Text+FontAssetFactory")]
    class FontAssetFactory: __il::Il2CppObject {
        methods {
            static fn CreateDefaultEditorFontAsset(font: __il::Gc<crate::UnityEngine::Font>, shader: __il::Gc<crate::UnityEngine::Shader>) -> __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>;
            static fn SetHideFlags(fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>);
            static fn SetupFontAssetSettings(fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>, shader: __il::Gc<crate::UnityEngine::Shader>);
        }
    }
}
