use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextResourceManager")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextResourceManager", feature = "UnityEngine+TextCore+Text+TextResourceManager")]
    class TextResourceManager: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+TextCore+Text+TextResourceManager+FontAssetRef")]
            pub FontAssetRef = crate::UnityEngine::TextCore::Text::TextResourceManager_FontAssetRef;
        }
        methods {
            static fn AddFontAsset(fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextResourceManager+FontAssetRef")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextResourceManager/FontAssetRef", feature = "UnityEngine+TextCore+Text+TextResourceManager+FontAssetRef")]
    struct TextResourceManager_FontAssetRef {
        fields {
            pub nameHashCode: i32,
            pub familyNameHashCode: i32,
            pub styleNameHashCode: i32,
            pub familyNameAndStyleHashCode: i64,
            pub fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>,
        }
        methods {
            inst fn _ctor(nameHashCode: i32, familyNameHashCode: i32, styleNameHashCode: i32, fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>) = ".ctor";
        }
    }
}
