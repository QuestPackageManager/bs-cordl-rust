use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Globalization+Unicode+SimpleCollator")]
cordl_type! {
    #[il2cpp("Mono.Globalization.Unicode", "SimpleCollator", feature = "Mono+Globalization+Unicode+SimpleCollator")]
    class SimpleCollator: __il::Il2CppObject {
        implements {
            crate::System::Globalization::ISimpleCollator,
        }
        fields {
            pub textInfo: __il::Gc<crate::System::Globalization::TextInfo>,
            pub cjkIndexer: __il::Gc<crate::Mono::Globalization::Unicode::CodePointIndexer>,
            pub contractions: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Mono::Globalization::Unicode::Contraction>>>,
            pub level2Maps: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Mono::Globalization::Unicode::Level2Map>>>,
            pub unsafeFlags: __il::Gc<__il::Il2CppArray<u8>>,
            pub cjkCatTable: __il::Gc<__il::Il2CppObject>,
            pub cjkLv1Table: __il::Gc<__il::Il2CppObject>,
            pub cjkLv2Table: __il::Gc<__il::Il2CppObject>,
            pub cjkLv2Indexer: __il::Gc<crate::Mono::Globalization::Unicode::CodePointIndexer>,
            pub lcid: i32,
            pub frenchSort: bool,
        }
        types {
            #[cfg(feature = "Mono+Globalization+Unicode+SimpleCollator+Context")]
            pub Context = crate::Mono::Globalization::Unicode::SimpleCollator_Context;
            #[cfg(feature = "Mono+Globalization+Unicode+SimpleCollator+Escape")]
            pub Escape = crate::Mono::Globalization::Unicode::SimpleCollator_Escape;
            #[cfg(feature = "Mono+Globalization+Unicode+SimpleCollator+ExtenderType")]
            pub ExtenderType = crate::Mono::Globalization::Unicode::SimpleCollator_ExtenderType;
            #[cfg(feature = "Mono+Globalization+Unicode+SimpleCollator+PreviousInfo")]
            pub PreviousInfo = crate::Mono::Globalization::Unicode::SimpleCollator_PreviousInfo;
        }
        methods {
            inst fn Category(cp: i32) -> u8;
            inst fn ClearBuffer(buffer: __il::Gc<__il::Il2CppObject>, _cordl_size: i32);
            inst fn Compare(s1: __il::Gc<__il::Il2CppString>, idx1: i32, len1: i32, s2: __il::Gc<__il::Il2CppString>, idx2: i32, len2: i32, options: crate::System::Globalization::CompareOptions) -> i32;
            inst fn CompareFlagPair(b1: bool, b2: bool) -> i32;
            inst fn CompareInternal(s1: __il::Gc<__il::Il2CppString>, idx1: i32, len1: i32, s2: __il::Gc<__il::Il2CppString>, idx2: i32, len2: i32, targetConsumed: __il::ByRefMut<bool>, sourceConsumed: __il::ByRefMut<bool>, skipHeadingExtenders: bool, immediateBreakup: bool, ctx: __il::ByRefMut<crate::Mono::Globalization::Unicode::SimpleCollator_Context>) -> i32;
            inst fn FillSortKeyRaw(i: i32, ext: crate::Mono::Globalization::Unicode::SimpleCollator_ExtenderType, buf: __il::Gc<crate::Mono::Globalization::Unicode::SortKeyBuffer>, opt: crate::System::Globalization::CompareOptions);
            inst fn FillSurrogateSortKeyRaw(i: i32, buf: __il::Gc<crate::Mono::Globalization::Unicode::SortKeyBuffer>);
            inst fn FilterExtender(i: i32, ext: crate::Mono::Globalization::Unicode::SimpleCollator_ExtenderType, opt: crate::System::Globalization::CompareOptions) -> i32;
            inst fn FilterOptions(i: i32, opt: crate::System::Globalization::CompareOptions) -> i32;
            inst fn GetContraction_Il2CppArray1(s: __il::Gc<__il::Il2CppString>, start: i32, end: i32, clist: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Mono::Globalization::Unicode::Contraction>>>) -> __il::Gc<crate::Mono::Globalization::Unicode::Contraction> = "GetContraction";
            inst fn GetContraction_Il2CppString_i32_i32_0(s: __il::Gc<__il::Il2CppString>, start: i32, end: i32) -> __il::Gc<crate::Mono::Globalization::Unicode::Contraction> = "GetContraction";
            inst fn GetExtenderType(i: i32) -> crate::Mono::Globalization::Unicode::SimpleCollator_ExtenderType;
            static fn GetNeutralCulture(info: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<crate::System::Globalization::CultureInfo>;
            inst fn GetSortKey_CompareOptions0(s: __il::Gc<__il::Il2CppString>, options: crate::System::Globalization::CompareOptions) -> __il::Gc<crate::System::Globalization::SortKey> = "GetSortKey";
            inst fn GetSortKey_i32_i32_CompareOptions1(s: __il::Gc<__il::Il2CppString>, start: i32, length: i32, options: crate::System::Globalization::CompareOptions) -> __il::Gc<crate::System::Globalization::SortKey> = "GetSortKey";
            inst fn GetSortKey_i32_i32_SortKeyBuffer_CompareOptions2(s: __il::Gc<__il::Il2CppString>, start: i32, end: i32, buf: __il::Gc<crate::Mono::Globalization::Unicode::SortKeyBuffer>, opt: crate::System::Globalization::CompareOptions) = "GetSortKey";
            inst fn GetTailContraction_Il2CppArray1(s: __il::Gc<__il::Il2CppString>, start: i32, end: i32, clist: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Mono::Globalization::Unicode::Contraction>>>) -> __il::Gc<crate::Mono::Globalization::Unicode::Contraction> = "GetTailContraction";
            inst fn GetTailContraction_Il2CppString_i32_i32_0(s: __il::Gc<__il::Il2CppString>, start: i32, end: i32) -> __il::Gc<crate::Mono::Globalization::Unicode::Contraction> = "GetTailContraction";
            inst fn IndexOfOrdinal_Il2CppChar1(s: __il::Gc<__il::Il2CppString>, target: __il::Il2CppChar, start: i32, length: i32) -> i32 = "IndexOfOrdinal";
            inst fn IndexOfOrdinal_Il2CppString0(s: __il::Gc<__il::Il2CppString>, target: __il::Gc<__il::Il2CppString>, start: i32, length: i32) -> i32 = "IndexOfOrdinal";
            inst fn IndexOfSortKey(s: __il::Gc<__il::Il2CppString>, start: i32, length: i32, sortkey: __il::Gc<__il::Il2CppObject>, target: __il::Il2CppChar, ti: i32, noLv4: bool, ctx: __il::ByRefMut<crate::Mono::Globalization::Unicode::SimpleCollator_Context>) -> i32;
            inst fn IndexOf_CompareOptions0(s: __il::Gc<__il::Il2CppString>, target: __il::Gc<__il::Il2CppString>, start: i32, length: i32, opt: crate::System::Globalization::CompareOptions) -> i32 = "IndexOf";
            inst fn IndexOf_Il2CppObject_ByRefMut1(s: __il::Gc<__il::Il2CppString>, target: __il::Gc<__il::Il2CppString>, start: i32, length: i32, targetSortKey: __il::Gc<__il::Il2CppObject>, ctx: __il::ByRefMut<crate::Mono::Globalization::Unicode::SimpleCollator_Context>) -> i32 = "IndexOf";
            static fn IsHalfKana(cp: i32, opt: crate::System::Globalization::CompareOptions) -> bool;
            static fn IsIgnorable(i: i32, opt: crate::System::Globalization::CompareOptions) -> bool;
            inst fn IsPrefix_CompareOptions0(src: __il::Gc<__il::Il2CppString>, target: __il::Gc<__il::Il2CppString>, opt: crate::System::Globalization::CompareOptions) -> bool = "IsPrefix";
            inst fn IsPrefix_i32_i32_CompareOptions1(s: __il::Gc<__il::Il2CppString>, target: __il::Gc<__il::Il2CppString>, start: i32, length: i32, opt: crate::System::Globalization::CompareOptions) -> bool = "IsPrefix";
            inst fn IsPrefix_i32_i32__cordl_bool_ByRefMut2(s: __il::Gc<__il::Il2CppString>, target: __il::Gc<__il::Il2CppString>, start: i32, length: i32, skipHeadingExtenders: bool, ctx: __il::ByRefMut<crate::Mono::Globalization::Unicode::SimpleCollator_Context>) -> bool = "IsPrefix";
            inst fn IsSafe(i: i32) -> bool;
            inst fn IsSuffix_CompareOptions0(src: __il::Gc<__il::Il2CppString>, target: __il::Gc<__il::Il2CppString>, opt: crate::System::Globalization::CompareOptions) -> bool = "IsSuffix";
            inst fn IsSuffix_i32_i32_CompareOptions1(s: __il::Gc<__il::Il2CppString>, target: __il::Gc<__il::Il2CppString>, start: i32, length: i32, opt: crate::System::Globalization::CompareOptions) -> bool = "IsSuffix";
            inst fn LastIndexOfOrdinal(s: __il::Gc<__il::Il2CppString>, target: __il::Gc<__il::Il2CppString>, start: i32, length: i32) -> i32;
            inst fn LastIndexOfSortKey(s: __il::Gc<__il::Il2CppString>, start: i32, orgStart: i32, length: i32, sortkey: __il::Gc<__il::Il2CppObject>, ti: i32, noLv4: bool, ctx: __il::ByRefMut<crate::Mono::Globalization::Unicode::SimpleCollator_Context>) -> i32;
            inst fn LastIndexOf_CompareOptions0(s: __il::Gc<__il::Il2CppString>, target: __il::Gc<__il::Il2CppString>, start: i32, length: i32, opt: crate::System::Globalization::CompareOptions) -> i32 = "LastIndexOf";
            inst fn LastIndexOf_Il2CppObject_ByRefMut1(s: __il::Gc<__il::Il2CppString>, target: __il::Gc<__il::Il2CppString>, start: i32, length: i32, targetSortKey: __il::Gc<__il::Il2CppObject>, ctx: __il::ByRefMut<crate::Mono::Globalization::Unicode::SimpleCollator_Context>) -> i32 = "LastIndexOf";
            inst fn Level1(cp: i32) -> u8;
            inst fn Level2(cp: i32, ext: crate::Mono::Globalization::Unicode::SimpleCollator_ExtenderType) -> u8;
            inst fn MatchesBackward(s: __il::Gc<__il::Il2CppString>, idx: __il::ByRefMut<i32>, end: i32, orgStart: i32, ti: i32, sortkey: __il::Gc<__il::Il2CppObject>, noLv4: bool, ctx: __il::ByRefMut<crate::Mono::Globalization::Unicode::SimpleCollator_Context>) -> bool;
            inst fn MatchesBackwardCore(s: __il::Gc<__il::Il2CppString>, idx: __il::ByRefMut<i32>, end: i32, orgStart: i32, ti: i32, sortkey: __il::Gc<__il::Il2CppObject>, noLv4: bool, ext: crate::Mono::Globalization::Unicode::SimpleCollator_ExtenderType, ct: __il::ByRefMut<__il::Gc<crate::Mono::Globalization::Unicode::Contraction>>, ctx: __il::ByRefMut<crate::Mono::Globalization::Unicode::SimpleCollator_Context>) -> bool;
            inst fn MatchesForward(s: __il::Gc<__il::Il2CppString>, idx: __il::ByRefMut<i32>, end: i32, ti: i32, sortkey: __il::Gc<__il::Il2CppObject>, noLv4: bool, ctx: __il::ByRefMut<crate::Mono::Globalization::Unicode::SimpleCollator_Context>) -> bool;
            inst fn MatchesForwardCore(s: __il::Gc<__il::Il2CppString>, idx: __il::ByRefMut<i32>, end: i32, ti: i32, sortkey: __il::Gc<__il::Il2CppObject>, noLv4: bool, ext: crate::Mono::Globalization::Unicode::SimpleCollator_ExtenderType, ct: __il::ByRefMut<__il::Gc<crate::Mono::Globalization::Unicode::Contraction>>, ctx: __il::ByRefMut<crate::Mono::Globalization::Unicode::SimpleCollator_Context>) -> bool;
            inst fn MatchesPrimitive(opt: crate::System::Globalization::CompareOptions, source: __il::Gc<__il::Il2CppObject>, si: i32, ext: crate::Mono::Globalization::Unicode::SimpleCollator_ExtenderType, target: __il::Gc<__il::Il2CppObject>, ti: i32, noLv4: bool) -> bool;
            ctor fn New(culture: __il::Gc<crate::System::Globalization::CultureInfo>);
            inst fn QuickIndexOf(s: __il::Gc<__il::Il2CppString>, target: __il::Gc<__il::Il2CppString>, start: i32, length: i32, testWasUnable: __il::ByRefMut<bool>) -> i32;
            inst fn SetCJKTable(culture: __il::Gc<crate::System::Globalization::CultureInfo>, cjkIndexer: __il::ByRefMut<__il::Gc<crate::Mono::Globalization::Unicode::CodePointIndexer>>, catTable: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, lv1Table: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, lv2Indexer: __il::ByRefMut<__il::Gc<crate::Mono::Globalization::Unicode::CodePointIndexer>>, lv2Table: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>);
            inst fn System_Globalization_ISimpleCollator_Compare(s1: __il::Gc<__il::Il2CppString>, idx1: i32, len1: i32, s2: __il::Gc<__il::Il2CppString>, idx2: i32, len2: i32, options: crate::System::Globalization::CompareOptions) -> i32 = "System.Globalization.ISimpleCollator.Compare";
            static fn ToDashTypeValue(ext: crate::Mono::Globalization::Unicode::SimpleCollator_ExtenderType, opt: crate::System::Globalization::CompareOptions) -> u8;
            inst fn _ctor(culture: __il::Gc<crate::System::Globalization::CultureInfo>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Globalization+Unicode+SimpleCollator+Context")]
cordl_type! {
    #[il2cpp("Mono.Globalization.Unicode", "SimpleCollator/Context", feature = "Mono+Globalization+Unicode+SimpleCollator+Context")]
    struct SimpleCollator_Context {
        fields {
            pub Option: crate::System::Globalization::CompareOptions,
            pub NeverMatchFlags: __il::Gc<__il::Il2CppObject>,
            pub AlwaysMatchFlags: __il::Gc<__il::Il2CppObject>,
            pub Buffer1: __il::Gc<__il::Il2CppObject>,
            pub Buffer2: __il::Gc<__il::Il2CppObject>,
            pub PrevCode: i32,
            pub PrevSortKey: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn _ctor(opt: crate::System::Globalization::CompareOptions, alwaysMatchFlags: __il::Gc<__il::Il2CppObject>, neverMatchFlags: __il::Gc<__il::Il2CppObject>, buffer1: __il::Gc<__il::Il2CppObject>, buffer2: __il::Gc<__il::Il2CppObject>, prev1: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Globalization+Unicode+SimpleCollator+Escape")]
cordl_type! {
    #[il2cpp("Mono.Globalization.Unicode", "SimpleCollator/Escape", feature = "Mono+Globalization+Unicode+SimpleCollator+Escape")]
    struct SimpleCollator_Escape {
        fields {
            pub Source: __il::Gc<__il::Il2CppString>,
            pub Index: i32,
            pub Start: i32,
            pub End: i32,
            pub Optional: i32,
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Globalization+Unicode+SimpleCollator+ExtenderType")]
cordl_type! {
    #[il2cpp("Mono.Globalization.Unicode", "SimpleCollator/ExtenderType")]
    enum SimpleCollator_ExtenderType: i32 {
        Buggy = 4i32,
        Conditional = 3i32,
        None = 0i32,
        Simple = 1i32,
        Voiced = 2i32,
    }
}
#[cfg(feature = "cordl_class_Mono+Globalization+Unicode+SimpleCollator+PreviousInfo")]
cordl_type! {
    #[il2cpp("Mono.Globalization.Unicode", "SimpleCollator/PreviousInfo", feature = "Mono+Globalization+Unicode+SimpleCollator+PreviousInfo")]
    struct SimpleCollator_PreviousInfo {
        fields {
            pub Code: i32,
            pub SortKey: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn _ctor(dummy: bool) = ".ctor";
        }
    }
}
