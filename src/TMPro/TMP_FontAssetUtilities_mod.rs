use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_FontAssetUtilities")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_FontAssetUtilities", feature = "TMPro+TMP_FontAssetUtilities")]
    class TMP_FontAssetUtilities: __il::Il2CppObject {
        methods {
            static fn GetCharacterFromFontAsset(unicode: u32, sourceFontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>, includeFallbacks: bool, fontStyle: crate::TMPro::FontStyles, fontWeight: crate::TMPro::FontWeight, isAlternativeTypeface: __il::ByRefMut<bool>) -> __il::Gc<crate::TMPro::TMP_Character>;
            static fn GetCharacterFromFontAsset_Internal(unicode: u32, sourceFontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>, includeFallbacks: bool, fontStyle: crate::TMPro::FontStyles, fontWeight: crate::TMPro::FontWeight, isAlternativeTypeface: __il::ByRefMut<bool>) -> __il::Gc<crate::TMPro::TMP_Character>;
            static fn GetCharacterFromFontAssets(unicode: u32, sourceFontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>, fontAssets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_FontAsset>>>, includeFallbacks: bool, fontStyle: crate::TMPro::FontStyles, fontWeight: crate::TMPro::FontWeight, isAlternativeTypeface: __il::ByRefMut<bool>) -> __il::Gc<crate::TMPro::TMP_Character>;
            static fn GetCodePoint_Il2CppArray1(codesPoints: __il::Gc<__il::Il2CppArray<u32>>, index: __il::ByRefMut<i32>) -> u32 = "GetCodePoint";
            static fn GetCodePoint_Il2CppString0(text: __il::Gc<__il::Il2CppString>, index: __il::ByRefMut<i32>) -> u32 = "GetCodePoint";
            static fn GetSpriteCharacterFromSpriteAsset(unicode: u32, spriteAsset: __il::Gc<crate::TMPro::TMP_SpriteAsset>, includeFallbacks: bool) -> __il::Gc<crate::TMPro::TMP_SpriteCharacter>;
            static fn GetSpriteCharacterFromSpriteAsset_Internal(unicode: u32, spriteAsset: __il::Gc<crate::TMPro::TMP_SpriteAsset>, includeFallbacks: bool) -> __il::Gc<crate::TMPro::TMP_SpriteCharacter>;
            static fn GetTextElementFromTextAssets(unicode: u32, sourceFontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>, textAssets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_Asset>>>, includeFallbacks: bool, fontStyle: crate::TMPro::FontStyles, fontWeight: crate::TMPro::FontWeight, isAlternativeTypeface: __il::ByRefMut<bool>) -> __il::Gc<crate::TMPro::TMP_TextElement>;
            ctor fn New();
            static fn SearchFallbacksForCharacter(unicode: u32, sourceFontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>, fontStyle: crate::TMPro::FontStyles, fontWeight: crate::TMPro::FontWeight, isAlternativeTypeface: __il::ByRefMut<bool>) -> __il::Gc<crate::TMPro::TMP_Character>;
            inst fn _ctor() = ".ctor";
            static fn get_instance() -> __il::Gc<crate::TMPro::TMP_FontAssetUtilities>;
        }
    }
}
