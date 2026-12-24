use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_TextParsingUtilities")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_TextParsingUtilities", feature = "TMPro+TMP_TextParsingUtilities")]
    class TMP_TextParsingUtilities: __il::Il2CppObject {
        consts {
            k_LookupStringL: &'static str = "-------------------------------- !-#$%&-()*+,-./0123456789:;<=>?@abcdefghijklmnopqrstuvwxyz[-]^_`abcdefghijklmnopqrstuvwxyz{|}~-";
            k_LookupStringU: &'static str = "-------------------------------- !-#$%&-()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[-]^_`ABCDEFGHIJKLMNOPQRSTUVWXYZ{|}~-";
        }
        methods {
            static fn ConvertToUTF32(highSurrogate: u32, lowSurrogate: u32) -> u32;
            static fn GetHashCode(s: __il::Gc<__il::Il2CppString>) -> i32;
            static fn GetHashCodeCaseSensitive(s: __il::Gc<__il::Il2CppString>) -> i32;
            static fn IsBaseGlyph(c: u32) -> bool;
            static fn IsCJK(c: u32) -> bool;
            static fn IsDiacriticalMark(c: u32) -> bool;
            static fn IsEmoji(c: u32) -> bool;
            static fn IsEmojiPresentationForm(c: u32) -> bool;
            static fn IsHangul(c: u32) -> bool;
            static fn IsHighSurrogate(c: u32) -> bool;
            static fn IsIgnorableForLigature(cp: u32) -> bool;
            static fn IsLowSurrogate(c: u32) -> bool;
            ctor fn New();
            static fn ToLowerASCIIFast_Il2CppChar0(c: __il::Il2CppChar) -> __il::Il2CppChar = "ToLowerASCIIFast";
            static fn ToLowerASCIIFast_u32_1(c: u32) -> u32 = "ToLowerASCIIFast";
            static fn ToUpperASCIIFast_Il2CppChar0(c: __il::Il2CppChar) -> __il::Il2CppChar = "ToUpperASCIIFast";
            static fn ToUpperASCIIFast_u32_1(c: u32) -> u32 = "ToUpperASCIIFast";
            inst fn _ctor() = ".ctor";
            static fn get_instance() -> __il::Gc<crate::TMPro::TMP_TextParsingUtilities>;
        }
    }
}
