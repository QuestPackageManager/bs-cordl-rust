use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+Unicode")]
cordl_type! {
    #[il2cpp("Unity.Collections", "Unicode", feature = "Unity+Collections+Unicode")]
    struct Unicode, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        consts {
            kMaximumValidCodePoint: i32 = 1114111i32;
        }
        types {
            #[cfg(feature = "Unity+Collections+Unicode+Rune")]
            pub Rune = crate::Unity::Collections::Unicode_Rune;
        }
        methods {
            static fn CountRunes(utf8Buffer: __il::Gc<__il::Il2CppObject>, utf8Length: i32, maxRunes: i32) -> i32;
            static fn FindUtf8CharStartInReverse(ptr: __il::Gc<__il::Il2CppObject>, index: __il::ByRefMut<i32>) -> i32;
            static fn IsLeadingSurrogate(c: __il::Il2CppChar) -> bool;
            static fn IsTrailingSurrogate(c: __il::Il2CppChar) -> bool;
            static fn IsValidCodePoint(codepoint: i32) -> bool;
            static fn NotTrailer(b: u8) -> bool;
            static fn UcsToUcs(rune: __il::ByRefMut<crate::Unity::Collections::Unicode_Rune>, buffer: __il::Gc<__il::Il2CppObject>, index: __il::ByRefMut<i32>, capacity: i32) -> crate::Unity::Collections::ConversionError;
            static fn UcsToUtf16(buffer: __il::Gc<__il::Il2CppObject>, index: __il::ByRefMut<i32>, capacity: i32, rune: crate::Unity::Collections::Unicode_Rune) -> crate::Unity::Collections::ConversionError;
            static fn UcsToUtf8(buffer: __il::Gc<__il::Il2CppObject>, index: __il::ByRefMut<i32>, capacity: i32, rune: crate::Unity::Collections::Unicode_Rune) -> crate::Unity::Collections::ConversionError;
            static fn Utf16ToUcs(rune: __il::ByRefMut<crate::Unity::Collections::Unicode_Rune>, buffer: __il::Gc<__il::Il2CppObject>, index: __il::ByRefMut<i32>, capacity: i32) -> crate::Unity::Collections::ConversionError;
            static fn Utf16ToUtf8(utf16Buffer: __il::Gc<__il::Il2CppObject>, utf16Length: i32, utf8Buffer: __il::Gc<__il::Il2CppObject>, utf8Length: __il::ByRefMut<i32>, utf8Capacity: i32) -> crate::Unity::Collections::ConversionError;
            static fn Utf8ToUcs(rune: __il::ByRefMut<crate::Unity::Collections::Unicode_Rune>, buffer: __il::Gc<__il::Il2CppObject>, index: __il::ByRefMut<i32>, capacity: i32) -> crate::Unity::Collections::ConversionError;
            static fn Utf8ToUcsReverse(rune: __il::ByRefMut<crate::Unity::Collections::Unicode_Rune>, buffer: __il::Gc<__il::Il2CppObject>, index: __il::ByRefMut<i32>, capacity: i32) -> crate::Unity::Collections::ConversionError;
            static fn Utf8ToUtf16(utf8Buffer: __il::Gc<__il::Il2CppObject>, utf8Length: i32, utf16Buffer: __il::Gc<__il::Il2CppObject>, utf16Length: __il::ByRefMut<i32>, utf16Capacity: i32) -> crate::Unity::Collections::ConversionError;
            static fn Utf8ToUtf8(srcBuffer: __il::Gc<__il::Il2CppObject>, srcLength: i32, destBuffer: __il::Gc<__il::Il2CppObject>, destLength: __il::ByRefMut<i32>, destCapacity: i32) -> crate::Unity::Collections::ConversionError;
            static fn get_BadRune() -> crate::Unity::Collections::Unicode_Rune;
            static fn get_ReplacementCharacter() -> crate::Unity::Collections::Unicode_Rune;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+Unicode+Rune")]
cordl_type! {
    #[il2cpp("Unity.Collections", "Unicode/Rune", feature = "Unity+Collections+Unicode+Rune")]
    struct Unicode_Rune {
        fields {
            pub value: i32,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn IsAscii() -> bool;
            inst fn IsDigit_1() -> bool = "IsDigit";
            static fn IsDigit_Unicode_Rune0(r: crate::Unity::Collections::Unicode_Rune) -> bool = "IsDigit";
            inst fn IsLatin1() -> bool;
            inst fn IsWhiteSpace() -> bool;
            inst fn LengthInUtf8Bytes() -> i32;
            inst fn ToLowerAscii() -> crate::Unity::Collections::Unicode_Rune;
            inst fn ToUpperAscii() -> crate::Unity::Collections::Unicode_Rune;
            inst fn _ctor(codepoint: i32) = ".ctor";
            static fn op_Equality(lhs: crate::Unity::Collections::Unicode_Rune, rhs: crate::Unity::Collections::Unicode_Rune) -> bool;
            static fn op_Implicit(codepoint: __il::Il2CppChar) -> crate::Unity::Collections::Unicode_Rune;
            static fn op_Inequality(lhs: crate::Unity::Collections::Unicode_Rune, rhs: crate::Unity::Collections::Unicode_Rune) -> bool;
        }
    }
}
