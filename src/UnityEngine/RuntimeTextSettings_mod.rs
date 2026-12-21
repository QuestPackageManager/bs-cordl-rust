use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RuntimeTextSettings")]
cordl_type! {
    #[il2cpp("UnityEngine", "RuntimeTextSettings", feature = "UnityEngine+RuntimeTextSettings")]
    class RuntimeTextSettings: crate::UnityEngine::TextCore::Text::TextSettings {
        methods {
            virtual(7) fn GetFontShader() -> __il::Gc<crate::UnityEngine::Shader>;
            virtual(4) fn GetStaticFallbackOSFontAsset() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>>>;
            ctor fn New();
            virtual(5) fn SetStaticFallbackOSFontAsset(fontAssets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>>>);
            inst fn _ctor() = ".ctor";
            static fn get_defaultTextSettings() -> __il::Gc<crate::UnityEngine::RuntimeTextSettings>;
        }
    }
}
