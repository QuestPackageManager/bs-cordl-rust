use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+SpriteAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "SpriteAsset", feature = "UnityEngine+TextCore+Text+SpriteAsset")]
    class SpriteAsset: crate::UnityEngine::TextCore::Text::TextAsset, marker = UnityObject {
        fields {
            pub m_NameLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>,
            pub m_GlyphIndexLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, i32>>,
            pub m_FaceInfo: crate::UnityEngine::TextCore::FaceInfo,
            pub m_SpriteAtlasTexture: __il::Gc<crate::UnityEngine::Texture>,
            pub _width_k__BackingField: f32,
            pub _height_k__BackingField: f32,
            pub m_SpriteCharacterTable: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::SpriteCharacter>>>,
            pub m_SpriteCharacterLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, __il::Gc<crate::UnityEngine::TextCore::Text::SpriteCharacter>>>,
            pub m_SpriteGlyphTable: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::SpriteGlyph>>>,
            pub m_SpriteGlyphLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, __il::Gc<crate::UnityEngine::TextCore::Text::SpriteGlyph>>>,
            pub fallbackSpriteAssets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>>>,
            pub m_IsSpriteAssetLookupTablesDirty: bool,
        }
        methods {
            inst fn Awake();
            inst fn GetSpriteIndexFromHashcode(hashCode: i32) -> i32;
            inst fn GetSpriteIndexFromName(name: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn GetSpriteIndexFromUnicode(unicode: u32) -> i32;
            ctor fn New();
            static fn SearchForSpriteByHashCode(spriteAsset: __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>, hashCode: i32, includeFallbacks: bool, spriteIndex: __il::ByRefMut<i32>, textSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextSettings>) -> __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>;
            static fn SearchForSpriteByHashCodeInternal_List_1_0(spriteAssets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>>>, hashCode: i32, searchFallbacks: bool, searchedSpriteAssets: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>, spriteIndex: __il::ByRefMut<i32>) -> __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset> = "SearchForSpriteByHashCodeInternal";
            static fn SearchForSpriteByHashCodeInternal_SpriteAsset1(spriteAsset: __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>, hashCode: i32, searchFallbacks: bool, searchedSpriteAssets: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>, spriteIndex: __il::ByRefMut<i32>) -> __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset> = "SearchForSpriteByHashCodeInternal";
            static fn SearchForSpriteByUnicode(spriteAsset: __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>, unicode: u32, includeFallbacks: bool, spriteIndex: __il::ByRefMut<i32>) -> __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>;
            static fn SearchForSpriteByUnicodeInternal_List_1_0(spriteAssets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>>>, unicode: u32, includeFallbacks: bool, searchedSpriteAssets: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>, spriteIndex: __il::ByRefMut<i32>) -> __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset> = "SearchForSpriteByUnicodeInternal";
            static fn SearchForSpriteByUnicodeInternal_SpriteAsset1(spriteAsset: __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>, unicode: u32, includeFallbacks: bool, searchedSpriteAssets: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>, spriteIndex: __il::ByRefMut<i32>) -> __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset> = "SearchForSpriteByUnicodeInternal";
            inst fn SortCharacterTable();
            inst fn SortGlyphAndCharacterTables();
            inst fn SortGlyphTable();
            inst fn UpdateLookupTables();
            inst fn _ctor() = ".ctor";
            inst fn get_faceInfo() -> crate::UnityEngine::TextCore::FaceInfo;
            inst fn get_height() -> f32;
            inst fn get_spriteCharacterLookupTable() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, __il::Gc<crate::UnityEngine::TextCore::Text::SpriteCharacter>>>;
            inst fn get_spriteCharacterTable() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::SpriteCharacter>>>;
            inst fn get_spriteGlyphTable() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::SpriteGlyph>>>;
            inst fn get_spriteSheet() -> __il::Gc<crate::UnityEngine::Texture>;
            inst fn get_width() -> f32;
            inst fn set_faceInfo(value: crate::UnityEngine::TextCore::FaceInfo);
            inst fn set_height(value: f32);
            inst fn set_spriteCharacterLookupTable(value: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, __il::Gc<crate::UnityEngine::TextCore::Text::SpriteCharacter>>>);
            inst fn set_spriteCharacterTable(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::SpriteCharacter>>>);
            inst fn set_spriteGlyphTable(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::SpriteGlyph>>>);
            inst fn set_spriteSheet(value: __il::Gc<crate::UnityEngine::Texture>);
            inst fn set_width(value: f32);
        }
    }
}
