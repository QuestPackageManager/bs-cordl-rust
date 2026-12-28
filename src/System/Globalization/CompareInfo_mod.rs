use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+CompareInfo")]
cordl_type! {
    #[il2cpp("System.Globalization", "CompareInfo", feature = "System+Globalization+CompareInfo")]
    class CompareInfo: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::IDeserializationCallback,
        }
        fields {
            pub m_name: __il::Gc<__il::Il2CppString>,
            pub _sortName: __il::Gc<__il::Il2CppString>,
            pub m_SortVersion: __il::Gc<crate::System::Globalization::SortVersion>,
            pub culture: i32,
            pub collator: __il::Gc<crate::System::Globalization::ISimpleCollator>,
        }
        consts {
            ValidCompareMaskOffFlags: i32 = -536870944i32;
            ValidHashCodeOfStringMaskOffFlags: i32 = -32i32;
            ValidIndexMaskOffFlags: i32 = -32i32;
            ValidSortkeyCtorMaskOffFlags: i32 = -536870944i32;
        }
        methods {
            inst fn CompareOptionIgnoreCase(string1: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, string2: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> i32;
            inst fn CompareOptionNone(string1: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, string2: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> i32;
            static fn CompareOrdinalIgnoreCase_Il2CppString_i32_i32_Il2CppString_i32_i32_0(strA: __il::Gc<__il::Il2CppString>, indexA: i32, lengthA: i32, strB: __il::Gc<__il::Il2CppString>, indexB: i32, lengthB: i32) -> i32 = "CompareOrdinalIgnoreCase";
            static fn CompareOrdinalIgnoreCase_ReadOnlySpan_1_ReadOnlySpan_1_1(strA: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, strB: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> i32 = "CompareOrdinalIgnoreCase";
            static fn CompareStringOrdinalIgnoreCase(pString1: __il::Gc<__il::Il2CppObject>, length1: i32, pString2: __il::Gc<__il::Il2CppObject>, length2: i32) -> i32;
            inst fn CompareString_Il2CppString0(string1: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, string2: __il::Gc<__il::Il2CppString>, options: crate::System::Globalization::CompareOptions) -> i32 = "CompareString";
            inst fn CompareString_ReadOnlySpan_1_1(string1: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, string2: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, options: crate::System::Globalization::CompareOptions) -> i32 = "CompareString";
            virtual(6) fn Compare_Il2CppString_Il2CppString0(string1: __il::Gc<__il::Il2CppString>, string2: __il::Gc<__il::Il2CppString>) -> i32 = "Compare";
            virtual(7) fn Compare_Il2CppString_Il2CppString_CompareOptions1(string1: __il::Gc<__il::Il2CppString>, string2: __il::Gc<__il::Il2CppString>, options: crate::System::Globalization::CompareOptions) -> i32 = "Compare";
            virtual(8) fn Compare_Il2CppString_i32_i32_Il2CppString_i32_i32_CompareOptions3(string1: __il::Gc<__il::Il2CppString>, offset1: i32, length1: i32, string2: __il::Gc<__il::Il2CppString>, offset2: i32, length2: i32, options: crate::System::Globalization::CompareOptions) -> i32 = "Compare";
            inst fn Compare_ReadOnlySpan_1_Il2CppString_CompareOptions2(string1: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, string2: __il::Gc<__il::Il2CppString>, options: crate::System::Globalization::CompareOptions) -> i32 = "Compare";
            inst fn CreateSortKey(source: __il::Gc<__il::Il2CppString>, options: crate::System::Globalization::CompareOptions) -> __il::Gc<crate::System::Globalization::SortKey>;
            inst fn CreateSortKeyCore(source: __il::Gc<__il::Il2CppString>, options: crate::System::Globalization::CompareOptions) -> __il::Gc<crate::System::Globalization::SortKey>;
            inst fn EndsWith_Il2CppString_Il2CppString0(source: __il::Gc<__il::Il2CppString>, suffix: __il::Gc<__il::Il2CppString>, options: crate::System::Globalization::CompareOptions) -> bool = "EndsWith";
            inst fn EndsWith_ReadOnlySpan_1_ReadOnlySpan_1_1(source: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, suffix: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, options: crate::System::Globalization::CompareOptions) -> bool = "EndsWith";
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn GetCollator() -> __il::Gc<crate::System::Globalization::ISimpleCollator>;
            static fn GetCompareInfo(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Globalization::CompareInfo>;
            inst fn GetHashCodeOfString(source: __il::Gc<__il::Il2CppString>, options: crate::System::Globalization::CompareOptions) -> i32;
            inst fn GetHashCodeOfStringCore(source: __il::Gc<__il::Il2CppString>, options: crate::System::Globalization::CompareOptions) -> i32;
            virtual(2) fn GetHashCode_0() -> i32 = "GetHashCode";
            virtual(18) fn GetHashCode_Il2CppString_CompareOptions1(source: __il::Gc<__il::Il2CppString>, options: crate::System::Globalization::CompareOptions) -> i32 = "GetHashCode";
            static fn GetIgnoreCaseHash(source: __il::Gc<__il::Il2CppString>) -> i32;
            virtual(17) fn GetSortKey(source: __il::Gc<__il::Il2CppString>, options: crate::System::Globalization::CompareOptions) -> __il::Gc<crate::System::Globalization::SortKey>;
            inst fn IndexOfCore_Il2CppString_Il2CppString_i32_i32_CompareOptions_Il2CppObject0(source: __il::Gc<__il::Il2CppString>, target: __il::Gc<__il::Il2CppString>, startIndex: i32, count: i32, options: crate::System::Globalization::CompareOptions, matchLengthPtr: __il::Gc<__il::Il2CppObject>) -> i32 = "IndexOfCore";
            inst fn IndexOfCore_ReadOnlySpan_1_ReadOnlySpan_1_CompareOptions_Il2CppObject1(source: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, target: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, options: crate::System::Globalization::CompareOptions, matchLengthPtr: __il::Gc<__il::Il2CppObject>) -> i32 = "IndexOfCore";
            static fn IndexOfOrdinalCore_Il2CppString_Il2CppString_i32_i32__cordl_bool0(source: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, startIndex: i32, count: i32, ignoreCase: bool) -> i32 = "IndexOfOrdinalCore";
            inst fn IndexOfOrdinalCore_ReadOnlySpan_1_ReadOnlySpan_1__cordl_bool1(source: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, ignoreCase: bool) -> i32 = "IndexOfOrdinalCore";
            inst fn IndexOfOrdinal_Il2CppString_Il2CppString_i32_i32__cordl_bool1(source: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, startIndex: i32, count: i32, ignoreCase: bool) -> i32 = "IndexOfOrdinal";
            inst fn IndexOfOrdinal_ReadOnlySpan_1_ReadOnlySpan_1__cordl_bool0(source: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, ignoreCase: bool) -> i32 = "IndexOfOrdinal";
            virtual(11) fn IndexOf_Il2CppString_Il2CppChar_CompareOptions0(source: __il::Gc<__il::Il2CppString>, value: __il::Il2CppChar, options: crate::System::Globalization::CompareOptions) -> i32 = "IndexOf";
            virtual(13) fn IndexOf_Il2CppString_Il2CppChar_i32_i32_CompareOptions2(source: __il::Gc<__il::Il2CppString>, value: __il::Il2CppChar, startIndex: i32, count: i32, options: crate::System::Globalization::CompareOptions) -> i32 = "IndexOf";
            virtual(12) fn IndexOf_Il2CppString_Il2CppString_CompareOptions1(source: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, options: crate::System::Globalization::CompareOptions) -> i32 = "IndexOf";
            virtual(14) fn IndexOf_Il2CppString_Il2CppString_i32_i32_CompareOptions3(source: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, startIndex: i32, count: i32, options: crate::System::Globalization::CompareOptions) -> i32 = "IndexOf";
            inst fn IndexOf_ReadOnlySpan_1_ReadOnlySpan_1_CompareOptions4(source: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, options: crate::System::Globalization::CompareOptions) -> i32 = "IndexOf";
            inst fn InitSort(culture: __il::Gc<crate::System::Globalization::CultureInfo>);
            inst fn InvariantCreateSortKey(source: __il::Gc<__il::Il2CppString>, options: crate::System::Globalization::CompareOptions) -> __il::Gc<crate::System::Globalization::SortKey>;
            static fn InvariantFindString(source: __il::Gc<__il::Il2CppObject>, sourceCount: i32, value: __il::Gc<__il::Il2CppObject>, valueCount: i32, ignoreCase: bool, start: bool) -> i32;
            static fn InvariantIndexOf_Il2CppString_Il2CppString_i32_i32__cordl_bool0(source: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, startIndex: i32, count: i32, ignoreCase: bool) -> i32 = "InvariantIndexOf";
            static fn InvariantIndexOf_ReadOnlySpan_1_ReadOnlySpan_1__cordl_bool1(source: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, ignoreCase: bool) -> i32 = "InvariantIndexOf";
            static fn InvariantLastIndexOf(source: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, startIndex: i32, count: i32, ignoreCase: bool) -> i32;
            static fn InvariantToUpper(c: __il::Il2CppChar) -> __il::Il2CppChar;
            virtual(9) fn IsPrefix_Il2CppString_Il2CppString0(source: __il::Gc<__il::Il2CppString>, prefix: __il::Gc<__il::Il2CppString>, options: crate::System::Globalization::CompareOptions) -> bool = "IsPrefix";
            inst fn IsPrefix_ReadOnlySpan_1_ReadOnlySpan_1_1(source: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, prefix: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, options: crate::System::Globalization::CompareOptions) -> bool = "IsPrefix";
            virtual(10) fn IsSuffix_Il2CppString_Il2CppString0(source: __il::Gc<__il::Il2CppString>, suffix: __il::Gc<__il::Il2CppString>, options: crate::System::Globalization::CompareOptions) -> bool = "IsSuffix";
            inst fn IsSuffix_ReadOnlySpan_1_ReadOnlySpan_1_1(source: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, suffix: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, options: crate::System::Globalization::CompareOptions) -> bool = "IsSuffix";
            inst fn LastIndexOfCore(source: __il::Gc<__il::Il2CppString>, target: __il::Gc<__il::Il2CppString>, startIndex: i32, count: i32, options: crate::System::Globalization::CompareOptions) -> i32;
            inst fn LastIndexOfOrdinal(source: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, startIndex: i32, count: i32, ignoreCase: bool) -> i32;
            static fn LastIndexOfOrdinalCore(source: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, startIndex: i32, count: i32, ignoreCase: bool) -> i32;
            virtual(15) fn LastIndexOf_CompareOptions0(source: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, options: crate::System::Globalization::CompareOptions) -> i32 = "LastIndexOf";
            virtual(16) fn LastIndexOf_i32_i32_CompareOptions1(source: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, startIndex: i32, count: i32, options: crate::System::Globalization::CompareOptions) -> i32 = "LastIndexOf";
            ctor fn New_1();
            ctor fn New_CultureInfo0(culture: __il::Gc<crate::System::Globalization::CultureInfo>);
            inst fn OnDeserialized_1() = "OnDeserialized";
            inst fn OnDeserialized_StreamingContext0(ctx: crate::System::Runtime::Serialization::StreamingContext) = "OnDeserialized";
            inst fn OnDeserializing(ctx: crate::System::Runtime::Serialization::StreamingContext);
            inst fn OnSerializing(ctx: crate::System::Runtime::Serialization::StreamingContext);
            inst fn StartsWith_Il2CppString_Il2CppString0(source: __il::Gc<__il::Il2CppString>, prefix: __il::Gc<__il::Il2CppString>, options: crate::System::Globalization::CompareOptions) -> bool = "StartsWith";
            inst fn StartsWith_ReadOnlySpan_1_ReadOnlySpan_1_1(source: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, prefix: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, options: crate::System::Globalization::CompareOptions) -> bool = "StartsWith";
            inst fn System_Runtime_Serialization_IDeserializationCallback_OnDeserialization(sender: __il::Gc<__il::Il2CppObject>) = "System.Runtime.Serialization.IDeserializationCallback.OnDeserialization";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_CultureInfo0(culture: __il::Gc<crate::System::Globalization::CultureInfo>) = ".ctor";
            virtual(5) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            static fn get_UseManagedCollation() -> bool;
            static fn internal_compare(str1: __il::Gc<__il::Il2CppString>, offset1: i32, length1: i32, str2: __il::Gc<__il::Il2CppString>, offset2: i32, length2: i32, options: crate::System::Globalization::CompareOptions) -> i32;
            static fn internal_compare_icall(str1: __il::Gc<__il::Il2CppObject>, length1: i32, str2: __il::Gc<__il::Il2CppObject>, length2: i32, options: crate::System::Globalization::CompareOptions) -> i32;
            inst fn internal_compare_managed(str1: __il::Gc<__il::Il2CppString>, offset1: i32, length1: i32, str2: __il::Gc<__il::Il2CppString>, offset2: i32, length2: i32, options: crate::System::Globalization::CompareOptions) -> i32;
            inst fn internal_compare_switch(str1: __il::Gc<__il::Il2CppString>, offset1: i32, length1: i32, str2: __il::Gc<__il::Il2CppString>, offset2: i32, length2: i32, options: crate::System::Globalization::CompareOptions) -> i32;
            static fn internal_index(source: __il::Gc<__il::Il2CppString>, sindex: i32, count: i32, value: __il::Gc<__il::Il2CppString>, first: bool) -> i32;
            static fn internal_index_icall(source: __il::Gc<__il::Il2CppObject>, sindex: i32, count: i32, value: __il::Gc<__il::Il2CppObject>, value_length: i32, first: bool) -> i32;
            inst fn internal_index_managed(s1: __il::Gc<__il::Il2CppString>, sindex: i32, count: i32, s2: __il::Gc<__il::Il2CppString>, opt: crate::System::Globalization::CompareOptions, first: bool) -> i32;
            inst fn internal_index_switch(s1: __il::Gc<__il::Il2CppString>, sindex: i32, count: i32, s2: __il::Gc<__il::Il2CppString>, opt: crate::System::Globalization::CompareOptions, first: bool) -> i32;
        }
    }
}
