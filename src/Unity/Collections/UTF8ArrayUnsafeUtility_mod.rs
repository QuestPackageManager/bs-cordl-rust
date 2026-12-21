use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+UTF8ArrayUnsafeUtility")]
cordl_type! {
    #[il2cpp("Unity.Collections", "UTF8ArrayUnsafeUtility", feature = "Unity+Collections+UTF8ArrayUnsafeUtility")]
    class UTF8ArrayUnsafeUtility: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Collections+UTF8ArrayUnsafeUtility+Comparison")]
            pub Comparison = crate::Unity::Collections::UTF8ArrayUnsafeUtility_Comparison;
        }
        methods {
            static fn AppendUTF8Bytes(dest: __il::Gc<__il::Il2CppObject>, destLength: __il::ByRefMut<i32>, destCapacity: i32, src: __il::Gc<__il::Il2CppObject>, srcLength: i32) -> crate::Unity::Collections::FormatError;
            static fn Append_i32_1(dest: __il::Gc<__il::Il2CppObject>, destLength: __il::ByRefMut<u16>, destUTF8MaxLengthInBytes: u16, src: __il::Gc<__il::Il2CppObject>, srcLength: i32) -> crate::Unity::Collections::CopyError = "Append";
            static fn Append_u16_0(dest: __il::Gc<__il::Il2CppObject>, destLength: __il::ByRefMut<u16>, destUTF8MaxLengthInBytes: u16, src: __il::Gc<__il::Il2CppObject>, srcLength: u16) -> crate::Unity::Collections::CopyError = "Append";
            static fn Append_u16_2(dest: __il::Gc<__il::Il2CppObject>, destLength: __il::ByRefMut<u16>, destUCS2MaxLengthInChars: u16, src: __il::Gc<__il::Il2CppObject>, srcLength: u16) -> crate::Unity::Collections::CopyError = "Append";
            static fn Copy_i32_i32_0(dest: __il::Gc<__il::Il2CppObject>, destLength: __il::ByRefMut<i32>, destUTF8MaxLengthInBytes: i32, src: __il::Gc<__il::Il2CppObject>, srcLength: i32) -> crate::Unity::Collections::CopyError = "Copy";
            static fn Copy_i32_i32_2(dest: __il::Gc<__il::Il2CppObject>, destLength: __il::ByRefMut<i32>, destUTF8MaxLengthInBytes: i32, src: __il::Gc<__il::Il2CppObject>, srcLength: i32) -> crate::Unity::Collections::CopyError = "Copy";
            static fn Copy_i32_i32_4(dest: __il::Gc<__il::Il2CppObject>, destLength: __il::ByRefMut<i32>, destUCS2MaxLengthInChars: i32, src: __il::Gc<__il::Il2CppObject>, srcLength: i32) -> crate::Unity::Collections::CopyError = "Copy";
            static fn Copy_u16_i32_1(dest: __il::Gc<__il::Il2CppObject>, destLength: __il::ByRefMut<u16>, destUTF8MaxLengthInBytes: u16, src: __il::Gc<__il::Il2CppObject>, srcLength: i32) -> crate::Unity::Collections::CopyError = "Copy";
            static fn Copy_u16_u16_3(dest: __il::Gc<__il::Il2CppObject>, destLength: __il::ByRefMut<u16>, destUTF8MaxLengthInBytes: u16, src: __il::Gc<__il::Il2CppObject>, srcLength: u16) -> crate::Unity::Collections::CopyError = "Copy";
            static fn Copy_u16_u16_5(dest: __il::Gc<__il::Il2CppObject>, destLength: __il::ByRefMut<u16>, destUCS2MaxLengthInChars: u16, src: __il::Gc<__il::Il2CppObject>, srcLength: u16) -> crate::Unity::Collections::CopyError = "Copy";
            static fn EqualsUTF8Bytes(aBytes: __il::Gc<__il::Il2CppObject>, aLength: i32, bBytes: __il::Gc<__il::Il2CppObject>, bLength: i32) -> bool;
            static fn StrCmp_Il2CppObject_i32_Il2CppObject_i32_0(utf8BufferA: __il::Gc<__il::Il2CppObject>, utf8LengthInBytesA: i32, utf8BufferB: __il::Gc<__il::Il2CppObject>, utf8LengthInBytesB: i32) -> i32 = "StrCmp";
            static fn StrCmp_Il2CppObject_i32_Il2CppObject_i32_1(utf8BufferA: __il::Gc<__il::Il2CppObject>, utf8LengthInBytesA: i32, runeBufferB: __il::Gc<__il::Il2CppObject>, lengthInRunesB: i32) -> i32 = "StrCmp";
            static fn StrCmp_Il2CppObject_i32_Il2CppObject_i32_2(utf16BufferA: __il::Gc<__il::Il2CppObject>, utf16LengthInCharsA: i32, utf16BufferB: __il::Gc<__il::Il2CppObject>, utf16LengthInCharsB: i32) -> i32 = "StrCmp";
            static fn StrCmp_Il2CppObject_i32_Il2CppObject_i32_3(utf8Buffer: __il::Gc<__il::Il2CppObject>, utf8LengthInBytes: i32, utf16Buffer: __il::Gc<__il::Il2CppObject>, utf16LengthInChars: i32) -> i32 = "StrCmp";
            static fn StrCmp_Il2CppObject_i32_Il2CppObject_i32_4(utf16Buffer: __il::Gc<__il::Il2CppObject>, utf16LengthInChars: i32, utf8Buffer: __il::Gc<__il::Il2CppObject>, utf8LengthInBytes: i32) -> i32 = "StrCmp";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+UTF8ArrayUnsafeUtility+Comparison")]
cordl_type! {
    #[il2cpp("Unity.Collections", "UTF8ArrayUnsafeUtility/Comparison", feature = "Unity+Collections+UTF8ArrayUnsafeUtility+Comparison")]
    struct UTF8ArrayUnsafeUtility_Comparison {
        fields {
            pub terminates: bool,
            pub result: i32,
        }
        methods {
            inst fn _ctor(runeA: crate::Unity::Collections::Unicode_Rune, errorA: crate::Unity::Collections::ConversionError, runeB: crate::Unity::Collections::Unicode_Rune, errorB: crate::Unity::Collections::ConversionError) = ".ctor";
        }
    }
}
