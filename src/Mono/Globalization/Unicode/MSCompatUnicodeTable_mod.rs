use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Globalization+Unicode+MSCompatUnicodeTable")]
cordl_type! {
    #[il2cpp("Mono.Globalization.Unicode", "MSCompatUnicodeTable", feature = "Mono+Globalization+Unicode+MSCompatUnicodeTable")]
    class MSCompatUnicodeTable: __il::Il2CppObject {
        methods {
            static fn BuildTailoringTables(culture: __il::Gc<crate::System::Globalization::CultureInfo>, t: __il::Gc<crate::Mono::Globalization::Unicode::TailoringInfo>, contractions: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<crate::Mono::Globalization::Unicode::Contraction>>>>, diacriticals: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<crate::Mono::Globalization::Unicode::Level2Map>>>>);
            static fn Category(cp: i32) -> u8;
            static fn FillCJK(culture: __il::Gc<__il::Il2CppString>, cjkIndexer: __il::ByRefMut<__il::Gc<crate::Mono::Globalization::Unicode::CodePointIndexer>>, catTable: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, lv1Table: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, lv2Indexer: __il::ByRefMut<__il::Gc<crate::Mono::Globalization::Unicode::CodePointIndexer>>, lv2Table: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>);
            static fn FillCJKCore(culture: __il::Gc<__il::Il2CppString>, cjkIndexer: __il::ByRefMut<__il::Gc<crate::Mono::Globalization::Unicode::CodePointIndexer>>, catTable: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, lv1Table: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, cjkLv2Indexer: __il::ByRefMut<__il::Gc<crate::Mono::Globalization::Unicode::CodePointIndexer>>, lv2Table: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>);
            static fn GetResource(name: __il::Gc<__il::Il2CppString>) -> crate::System::IntPtr;
            static fn GetTailoringInfo(lcid: i32) -> __il::Gc<crate::Mono::Globalization::Unicode::TailoringInfo>;
            static fn HasSpecialWeight(c: __il::Il2CppChar) -> bool;
            static fn IsHalfWidthKana(c: __il::Il2CppChar) -> bool;
            static fn IsHiragana(c: __il::Il2CppChar) -> bool;
            static fn IsIgnorable(cp: i32, flag: u8) -> bool;
            static fn IsIgnorableNonSpacing(cp: i32) -> bool;
            static fn IsJapaneseSmallLetter(c: __il::Il2CppChar) -> bool;
            static fn Level1(cp: i32) -> u8;
            static fn Level2(cp: i32) -> u8;
            static fn Level3(cp: i32) -> u8;
            static fn SetCJKReferences(name: __il::Gc<__il::Il2CppString>, cjkIndexer: __il::ByRefMut<__il::Gc<crate::Mono::Globalization::Unicode::CodePointIndexer>>, catTable: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, lv1Table: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, lv2Indexer: __il::ByRefMut<__il::Gc<crate::Mono::Globalization::Unicode::CodePointIndexer>>, lv2Table: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>);
            static fn ToKanaTypeInsensitive(i: i32) -> i32;
            static fn ToWidthCompat(i: i32) -> i32;
            static fn UInt32FromBytePtr(raw: __il::Gc<__il::Il2CppObject>, idx: u32) -> u32;
            static fn get_IsReady() -> bool;
        }
    }
}
