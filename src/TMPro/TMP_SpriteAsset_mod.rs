use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_SpriteAsset")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_SpriteAsset", feature = "TMPro+TMP_SpriteAsset")]
    class TMP_SpriteAsset: crate::TMPro::TMP_Asset, marker = UnityObject {
        fields {
            pub m_NameLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>,
            pub m_GlyphIndexLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, i32>>,
            pub spriteSheet: __il::Gc<crate::UnityEngine::Texture>,
            pub m_SpriteCharacterTable: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_SpriteCharacter>>>,
            pub m_SpriteCharacterLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, __il::Gc<crate::TMPro::TMP_SpriteCharacter>>>,
            pub m_GlyphTable: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_SpriteGlyph>>>,
            pub m_SpriteGlyphLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, __il::Gc<crate::TMPro::TMP_SpriteGlyph>>>,
            pub spriteInfoList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_Sprite>>>,
            pub fallbackSpriteAssets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_SpriteAsset>>>,
            pub m_IsSpriteAssetLookupTablesDirty: bool,
        }
        methods {
            inst fn Awake();
            inst fn GetDefaultSpriteMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn GetSpriteIndexFromHashcode(hashCode: i32) -> i32;
            inst fn GetSpriteIndexFromName(name: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn GetSpriteIndexFromUnicode(unicode: u32) -> i32;
            ctor fn New();
            static fn SearchForSpriteByHashCode(spriteAsset: __il::Gc<crate::TMPro::TMP_SpriteAsset>, hashCode: i32, includeFallbacks: bool, spriteIndex: __il::ByRefMut<i32>) -> __il::Gc<crate::TMPro::TMP_SpriteAsset>;
            static fn SearchForSpriteByHashCodeInternal_List_1_0(spriteAssets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_SpriteAsset>>>, hashCode: i32, searchFallbacks: bool, spriteIndex: __il::ByRefMut<i32>) -> __il::Gc<crate::TMPro::TMP_SpriteAsset> = "SearchForSpriteByHashCodeInternal";
            static fn SearchForSpriteByHashCodeInternal_TMP_SpriteAsset1(spriteAsset: __il::Gc<crate::TMPro::TMP_SpriteAsset>, hashCode: i32, searchFallbacks: bool, spriteIndex: __il::ByRefMut<i32>) -> __il::Gc<crate::TMPro::TMP_SpriteAsset> = "SearchForSpriteByHashCodeInternal";
            static fn SearchForSpriteByUnicode(spriteAsset: __il::Gc<crate::TMPro::TMP_SpriteAsset>, unicode: u32, includeFallbacks: bool, spriteIndex: __il::ByRefMut<i32>) -> __il::Gc<crate::TMPro::TMP_SpriteAsset>;
            static fn SearchForSpriteByUnicodeInternal_List_1_0(spriteAssets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_SpriteAsset>>>, unicode: u32, includeFallbacks: bool, spriteIndex: __il::ByRefMut<i32>) -> __il::Gc<crate::TMPro::TMP_SpriteAsset> = "SearchForSpriteByUnicodeInternal";
            static fn SearchForSpriteByUnicodeInternal_TMP_SpriteAsset1(spriteAsset: __il::Gc<crate::TMPro::TMP_SpriteAsset>, unicode: u32, includeFallbacks: bool, spriteIndex: __il::ByRefMut<i32>) -> __il::Gc<crate::TMPro::TMP_SpriteAsset> = "SearchForSpriteByUnicodeInternal";
            inst fn SortCharacterTable();
            inst fn SortGlyphAndCharacterTables();
            inst fn SortGlyphTable();
            inst fn UpdateLookupTables();
            inst fn UpgradeSpriteAsset();
            inst fn _ctor() = ".ctor";
            inst fn get_spriteCharacterLookupTable() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, __il::Gc<crate::TMPro::TMP_SpriteCharacter>>>;
            inst fn get_spriteCharacterTable() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_SpriteCharacter>>>;
            inst fn get_spriteGlyphTable() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_SpriteGlyph>>>;
            inst fn set_spriteCharacterLookupTable(value: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, __il::Gc<crate::TMPro::TMP_SpriteCharacter>>>);
            inst fn set_spriteCharacterTable(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_SpriteCharacter>>>);
            inst fn set_spriteGlyphTable(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_SpriteGlyph>>>);
        }
    }
}
