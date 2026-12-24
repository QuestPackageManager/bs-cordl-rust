use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+String")]
cordl_type! {
    #[il2cpp("System", "String", feature = "System+String")]
    class String: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<__il::Il2CppChar>,
            crate::System::Collections::IEnumerable,
            crate::System::ICloneable,
            crate::System::IComparable,
            crate::System::IComparable_1<__il::Gc<__il::Il2CppString>>,
            crate::System::IConvertible,
            crate::System::IEquatable_1<__il::Gc<__il::Il2CppString>>,
        }
        fields {
            pub _stringLength: i32,
            pub _firstChar: __il::Il2CppChar,
        }
        consts {
            PROBABILISTICMAP_BLOCK_INDEX_MASK: i32 = 7i32;
            PROBABILISTICMAP_BLOCK_INDEX_SHIFT: i32 = 3i32;
            PROBABILISTICMAP_SIZE: i32 = 8i32;
            StackallocIntBufferSizeLimit: i32 = 128i32;
        }
        types {
            #[cfg(feature = "System+String+ProbabilisticMap")]
            pub ProbabilisticMap = crate::System::String_ProbabilisticMap;
            #[cfg(feature = "System+String+TrimType")]
            pub TrimType = crate::System::String_TrimType;
        }
        methods {
            static fn ArrayContains(searchChar: __il::Il2CppChar, anyOf: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> bool;
            static fn CheckStringComparison(comparisonType: crate::System::StringComparison);
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            static fn CompareOrdinalHelper_Il2CppString1(strA: __il::Gc<__il::Il2CppString>, strB: __il::Gc<__il::Il2CppString>) -> i32 = "CompareOrdinalHelper";
            static fn CompareOrdinalHelper_i32_i32_Il2CppString_i32_i32_0(strA: __il::Gc<__il::Il2CppString>, indexA: i32, countA: i32, strB: __il::Gc<__il::Il2CppString>, indexB: i32, countB: i32) -> i32 = "CompareOrdinalHelper";
            static fn CompareOrdinal_Il2CppString_Il2CppString0(strA: __il::Gc<__il::Il2CppString>, strB: __il::Gc<__il::Il2CppString>) -> i32 = "CompareOrdinal";
            static fn CompareOrdinal_Il2CppString_i32_Il2CppString_i32_i32_2(strA: __il::Gc<__il::Il2CppString>, indexA: i32, strB: __il::Gc<__il::Il2CppString>, indexB: i32, length: i32) -> i32 = "CompareOrdinal";
            static fn CompareOrdinal_ReadOnlySpan_1_ReadOnlySpan_1_1(strA: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, strB: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> i32 = "CompareOrdinal";
            inst fn CompareTo_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareTo";
            inst fn CompareTo_Il2CppString1(strB: __il::Gc<__il::Il2CppString>) -> i32 = "CompareTo";
            static fn Compare_Il2CppString0(strA: __il::Gc<__il::Il2CppString>, strB: __il::Gc<__il::Il2CppString>) -> i32 = "Compare";
            static fn Compare_Il2CppString_CultureInfo_CompareOptions3(strA: __il::Gc<__il::Il2CppString>, strB: __il::Gc<__il::Il2CppString>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, options: crate::System::Globalization::CompareOptions) -> i32 = "Compare";
            static fn Compare_Il2CppString_StringComparison2(strA: __il::Gc<__il::Il2CppString>, strB: __il::Gc<__il::Il2CppString>, comparisonType: crate::System::StringComparison) -> i32 = "Compare";
            static fn Compare_Il2CppString__cordl_bool1(strA: __il::Gc<__il::Il2CppString>, strB: __il::Gc<__il::Il2CppString>, ignoreCase: bool) -> i32 = "Compare";
            static fn Compare_Il2CppString__cordl_bool_CultureInfo4(strA: __il::Gc<__il::Il2CppString>, strB: __il::Gc<__il::Il2CppString>, ignoreCase: bool, culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> i32 = "Compare";
            static fn Compare_i32_Il2CppString_i32_i32_5(strA: __il::Gc<__il::Il2CppString>, indexA: i32, strB: __il::Gc<__il::Il2CppString>, indexB: i32, length: i32) -> i32 = "Compare";
            static fn Compare_i32_Il2CppString_i32_i32_StringComparison7(strA: __il::Gc<__il::Il2CppString>, indexA: i32, strB: __il::Gc<__il::Il2CppString>, indexB: i32, length: i32, comparisonType: crate::System::StringComparison) -> i32 = "Compare";
            static fn Compare_i32_Il2CppString_i32_i32__cordl_bool6(strA: __il::Gc<__il::Il2CppString>, indexA: i32, strB: __il::Gc<__il::Il2CppString>, indexB: i32, length: i32, ignoreCase: bool) -> i32 = "Compare";
            static fn Concat_IEnumerable_1_3(values: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppString> = "Concat";
            static fn Concat_Il2CppArray2(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString> = "Concat";
            static fn Concat_Il2CppArray7(values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppString> = "Concat";
            static fn Concat_Il2CppObject_Il2CppObject0(arg0: __il::Gc<__il::Il2CppObject>, arg1: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "Concat";
            static fn Concat_Il2CppObject_Il2CppObject_Il2CppObject1(arg0: __il::Gc<__il::Il2CppObject>, arg1: __il::Gc<__il::Il2CppObject>, arg2: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "Concat";
            static fn Concat_Il2CppString_Il2CppString4(str0: __il::Gc<__il::Il2CppString>, str1: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "Concat";
            static fn Concat_Il2CppString_Il2CppString_Il2CppString5(str0: __il::Gc<__il::Il2CppString>, str1: __il::Gc<__il::Il2CppString>, str2: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "Concat";
            static fn Concat_Il2CppString_Il2CppString_Il2CppString_Il2CppString6(str0: __il::Gc<__il::Il2CppString>, str1: __il::Gc<__il::Il2CppString>, str2: __il::Gc<__il::Il2CppString>, str3: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "Concat";
            inst fn Contains_Il2CppChar2(value: __il::Il2CppChar) -> bool = "Contains";
            inst fn Contains_Il2CppChar_StringComparison3(value: __il::Il2CppChar, comparisonType: crate::System::StringComparison) -> bool = "Contains";
            inst fn Contains_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> bool = "Contains";
            inst fn Contains_Il2CppString_StringComparison1(value: __il::Gc<__il::Il2CppString>, comparisonType: crate::System::StringComparison) -> bool = "Contains";
            static fn Copy(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn CopyTo(sourceIndex: i32, destination: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, destinationIndex: i32, count: i32);
            static fn Create<TState>(length: i32, state: TState, action: __il::Gc<crate::System::Buffers::SpanAction_2<__il::Il2CppChar, TState>>) -> __il::Gc<__il::Il2CppString>;
            static fn CreateFromChar(c: __il::Il2CppChar) -> __il::Gc<__il::Il2CppString>;
            static fn CreateStringForSByteConstructor(pb: __il::Gc<__il::Il2CppObject>, numBytes: i32) -> __il::Gc<__il::Il2CppString>;
            static fn CreateStringFromEncoding(bytes: __il::Gc<__il::Il2CppObject>, byteLength: i32, encoding: __il::Gc<crate::System::Text::Encoding>) -> __il::Gc<__il::Il2CppString>;
            inst fn CreateString_Il2CppArray3(val: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<__il::Il2CppString> = "CreateString";
            inst fn CreateString_Il2CppArray_i32_i32_2(val: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32, length: i32) -> __il::Gc<__il::Il2CppString> = "CreateString";
            inst fn CreateString_Il2CppChar_i32_4(c: __il::Il2CppChar, count: i32) -> __il::Gc<__il::Il2CppString> = "CreateString";
            inst fn CreateString_Il2CppObject_i32_i32_0(value: __il::Gc<__il::Il2CppObject>, startIndex: i32, length: i32) -> __il::Gc<__il::Il2CppString> = "CreateString";
            inst fn CreateString_Il2CppObject_i32_i32_1(value: __il::Gc<__il::Il2CppObject>, startIndex: i32, length: i32) -> __il::Gc<__il::Il2CppString> = "CreateString";
            inst fn CreateString_Il2CppObject_i32_i32_Encoding5(value: __il::Gc<__il::Il2CppObject>, startIndex: i32, length: i32, enc: __il::Gc<crate::System::Text::Encoding>) -> __il::Gc<__il::Il2CppString> = "CreateString";
            inst fn CreateString_ReadOnlySpan_1_6(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> __il::Gc<__il::Il2CppString> = "CreateString";
            inst fn CreateTrimmedString(start: i32, end: i32) -> __il::Gc<__il::Il2CppString>;
            static fn Ctor_Il2CppArray0(value: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<__il::Il2CppString> = "Ctor";
            static fn Ctor_Il2CppArray_i32_i32_1(value: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32, length: i32) -> __il::Gc<__il::Il2CppString> = "Ctor";
            static fn Ctor_Il2CppChar_i32_5(c: __il::Il2CppChar, count: i32) -> __il::Gc<__il::Il2CppString> = "Ctor";
            static fn Ctor_Il2CppObject_i32_i32_2(ptr: __il::Gc<__il::Il2CppObject>, startIndex: i32, length: i32) -> __il::Gc<__il::Il2CppString> = "Ctor";
            static fn Ctor_Il2CppObject_i32_i32_3(value: __il::Gc<__il::Il2CppObject>, startIndex: i32, length: i32) -> __il::Gc<__il::Il2CppString> = "Ctor";
            static fn Ctor_Il2CppObject_i32_i32_Encoding4(value: __il::Gc<__il::Il2CppObject>, startIndex: i32, length: i32, enc: __il::Gc<crate::System::Text::Encoding>) -> __il::Gc<__il::Il2CppString> = "Ctor";
            static fn Ctor_ReadOnlySpan_1_6(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> __il::Gc<__il::Il2CppString> = "Ctor";
            inst fn EndsWith_Il2CppChar2(value: __il::Il2CppChar) -> bool = "EndsWith";
            inst fn EndsWith_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> bool = "EndsWith";
            inst fn EndsWith_Il2CppString_StringComparison1(value: __il::Gc<__il::Il2CppString>, comparisonType: crate::System::StringComparison) -> bool = "EndsWith";
            static fn EqualsHelper(strA: __il::Gc<__il::Il2CppString>, strB: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Il2CppString1(value: __il::Gc<__il::Il2CppString>) -> bool = "Equals";
            static fn Equals_Il2CppString_Il2CppString3(a: __il::Gc<__il::Il2CppString>, b: __il::Gc<__il::Il2CppString>) -> bool = "Equals";
            static fn Equals_Il2CppString_Il2CppString_StringComparison4(a: __il::Gc<__il::Il2CppString>, b: __il::Gc<__il::Il2CppString>, comparisonType: crate::System::StringComparison) -> bool = "Equals";
            inst fn Equals_Il2CppString_StringComparison2(value: __il::Gc<__il::Il2CppString>, comparisonType: crate::System::StringComparison) -> bool = "Equals";
            static fn FastAllocateString(length: i32) -> __il::Gc<__il::Il2CppString>;
            static fn FillStringChecked(dest: __il::Gc<__il::Il2CppString>, destPos: i32, src: __il::Gc<__il::Il2CppString>);
            static fn FormatHelper(provider: __il::Gc<crate::System::IFormatProvider>, format: __il::Gc<__il::Il2CppString>, args: crate::System::ParamsArray) -> __il::Gc<__il::Il2CppString>;
            static fn Format_IFormatProvider_Il2CppString_Il2CppArray7(provider: __il::Gc<crate::System::IFormatProvider>, format: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString> = "Format";
            static fn Format_IFormatProvider_Il2CppString_Il2CppObject4(provider: __il::Gc<crate::System::IFormatProvider>, format: __il::Gc<__il::Il2CppString>, arg0: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "Format";
            static fn Format_IFormatProvider_Il2CppString_Il2CppObject_Il2CppObject5(provider: __il::Gc<crate::System::IFormatProvider>, format: __il::Gc<__il::Il2CppString>, arg0: __il::Gc<__il::Il2CppObject>, arg1: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "Format";
            static fn Format_IFormatProvider_Il2CppString_Il2CppObject_Il2CppObject_Il2CppObject6(provider: __il::Gc<crate::System::IFormatProvider>, format: __il::Gc<__il::Il2CppString>, arg0: __il::Gc<__il::Il2CppObject>, arg1: __il::Gc<__il::Il2CppObject>, arg2: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "Format";
            static fn Format_Il2CppString_Il2CppArray3(format: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString> = "Format";
            static fn Format_Il2CppString_Il2CppObject0(format: __il::Gc<__il::Il2CppString>, arg0: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "Format";
            static fn Format_Il2CppString_Il2CppObject_Il2CppObject1(format: __il::Gc<__il::Il2CppString>, arg0: __il::Gc<__il::Il2CppObject>, arg1: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "Format";
            static fn Format_Il2CppString_Il2CppObject_Il2CppObject_Il2CppObject2(format: __il::Gc<__il::Il2CppString>, arg0: __il::Gc<__il::Il2CppObject>, arg1: __il::Gc<__il::Il2CppObject>, arg2: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "Format";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetLegacyNonRandomizedHashCode() -> i32;
            inst fn GetRawStringData() -> __il::Il2CppChar as __il::ByRefMut<__il::Il2CppChar>;
            inst fn GetTypeCode() -> crate::System::TypeCode;
            inst fn IndexOfAny_Il2CppArray0(anyOf: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> i32 = "IndexOfAny";
            inst fn IndexOfAny_Il2CppArray_i32_1(anyOf: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32) -> i32 = "IndexOfAny";
            inst fn IndexOfAny_Il2CppArray_i32_i32_2(anyOf: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32, count: i32) -> i32 = "IndexOfAny";
            inst fn IndexOfAny_Il2CppChar_Il2CppChar_Il2CppChar_i32_i32_4(value1: __il::Il2CppChar, value2: __il::Il2CppChar, value3: __il::Il2CppChar, startIndex: i32, count: i32) -> i32 = "IndexOfAny";
            inst fn IndexOfAny_Il2CppChar_Il2CppChar_i32_i32_3(value1: __il::Il2CppChar, value2: __il::Il2CppChar, startIndex: i32, count: i32) -> i32 = "IndexOfAny";
            inst fn IndexOfCharArray(anyOf: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32, count: i32) -> i32;
            inst fn IndexOfUnchecked(value: __il::Gc<__il::Il2CppString>, startIndex: i32, count: i32) -> i32;
            inst fn IndexOfUncheckedIgnoreCase(value: __il::Gc<__il::Il2CppString>, startIndex: i32, count: i32) -> i32;
            inst fn IndexOf_Il2CppChar0(value: __il::Il2CppChar) -> i32 = "IndexOf";
            inst fn IndexOf_Il2CppChar_StringComparison2(value: __il::Il2CppChar, comparisonType: crate::System::StringComparison) -> i32 = "IndexOf";
            inst fn IndexOf_Il2CppChar_i32_1(value: __il::Il2CppChar, startIndex: i32) -> i32 = "IndexOf";
            inst fn IndexOf_Il2CppChar_i32_i32_3(value: __il::Il2CppChar, startIndex: i32, count: i32) -> i32 = "IndexOf";
            inst fn IndexOf_Il2CppString4(value: __il::Gc<__il::Il2CppString>) -> i32 = "IndexOf";
            inst fn IndexOf_Il2CppString_StringComparison6(value: __il::Gc<__il::Il2CppString>, comparisonType: crate::System::StringComparison) -> i32 = "IndexOf";
            inst fn IndexOf_Il2CppString_i32_5(value: __il::Gc<__il::Il2CppString>, startIndex: i32) -> i32 = "IndexOf";
            inst fn IndexOf_Il2CppString_i32_StringComparison7(value: __il::Gc<__il::Il2CppString>, startIndex: i32, comparisonType: crate::System::StringComparison) -> i32 = "IndexOf";
            inst fn IndexOf_Il2CppString_i32_i32_StringComparison8(value: __il::Gc<__il::Il2CppString>, startIndex: i32, count: i32, comparisonType: crate::System::StringComparison) -> i32 = "IndexOf";
            static fn InitializeProbabilisticMap(charMap: __il::Gc<__il::Il2CppObject>, anyOf: crate::System::ReadOnlySpan_1<__il::Il2CppChar>);
            inst fn Insert(startIndex: i32, value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn Intern(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn InternalIntern(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn InternalIsInterned(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn InternalSubString(startIndex: i32, length: i32) -> __il::Gc<__il::Il2CppString>;
            static fn IsCharBitSet(charMap: __il::Gc<__il::Il2CppObject>, value: u8) -> bool;
            static fn IsInterned(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn IsNullOrEmpty(value: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsNullOrWhiteSpace(value: __il::Gc<__il::Il2CppString>) -> bool;
            static fn JoinCore_IEnumerable_1_1<T>(separator: __il::Gc<__il::Il2CppObject>, separatorLength: i32, values: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> __il::Gc<__il::Il2CppString> = "JoinCore";
            static fn JoinCore_Il2CppArray0(separator: __il::Gc<__il::Il2CppObject>, separatorLength: i32, values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString> = "JoinCore";
            static fn JoinCore_Il2CppArray_i32_i32_2(separator: __il::Gc<__il::Il2CppObject>, separatorLength: i32, value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, startIndex: i32, count: i32) -> __il::Gc<__il::Il2CppString> = "JoinCore";
            static fn Join_Il2CppChar_IEnumerable_1_1<T>(separator: __il::Il2CppChar, values: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> __il::Gc<__il::Il2CppString> = "Join";
            static fn Join_Il2CppChar_Il2CppArray0(separator: __il::Il2CppChar, value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppString> = "Join";
            static fn Join_Il2CppChar_Il2CppArray_i32_i32_2(separator: __il::Il2CppChar, value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, startIndex: i32, count: i32) -> __il::Gc<__il::Il2CppString> = "Join";
            static fn Join_Il2CppString_IEnumerable_1_5<T>(separator: __il::Gc<__il::Il2CppString>, values: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> __il::Gc<__il::Il2CppString> = "Join";
            static fn Join_Il2CppString_IEnumerable_1_6(separator: __il::Gc<__il::Il2CppString>, values: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppString> = "Join";
            static fn Join_Il2CppString_Il2CppArray3(separator: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppString> = "Join";
            static fn Join_Il2CppString_Il2CppArray4(separator: __il::Gc<__il::Il2CppString>, values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString> = "Join";
            static fn Join_Il2CppString_Il2CppArray_i32_i32_7(separator: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, startIndex: i32, count: i32) -> __il::Gc<__il::Il2CppString> = "Join";
            inst fn LastIndexOfAny_Il2CppArray0(anyOf: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> i32 = "LastIndexOfAny";
            inst fn LastIndexOfAny_i32_1(anyOf: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32) -> i32 = "LastIndexOfAny";
            inst fn LastIndexOfAny_i32_i32_2(anyOf: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32, count: i32) -> i32 = "LastIndexOfAny";
            inst fn LastIndexOfCharArray(anyOf: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32, count: i32) -> i32;
            inst fn LastIndexOfUnchecked(value: __il::Gc<__il::Il2CppString>, startIndex: i32, count: i32) -> i32;
            inst fn LastIndexOfUncheckedIgnoreCase(value: __il::Gc<__il::Il2CppString>, startIndex: i32, count: i32) -> i32;
            inst fn LastIndexOf_Il2CppChar0(value: __il::Il2CppChar) -> i32 = "LastIndexOf";
            inst fn LastIndexOf_Il2CppChar_i32_1(value: __il::Il2CppChar, startIndex: i32) -> i32 = "LastIndexOf";
            inst fn LastIndexOf_Il2CppChar_i32_i32_2(value: __il::Il2CppChar, startIndex: i32, count: i32) -> i32 = "LastIndexOf";
            inst fn LastIndexOf_Il2CppString3(value: __il::Gc<__il::Il2CppString>) -> i32 = "LastIndexOf";
            inst fn LastIndexOf_Il2CppString_StringComparison4(value: __il::Gc<__il::Il2CppString>, comparisonType: crate::System::StringComparison) -> i32 = "LastIndexOf";
            inst fn LastIndexOf_Il2CppString_i32_StringComparison5(value: __il::Gc<__il::Il2CppString>, startIndex: i32, comparisonType: crate::System::StringComparison) -> i32 = "LastIndexOf";
            inst fn LastIndexOf_Il2CppString_i32_i32_StringComparison6(value: __il::Gc<__il::Il2CppString>, startIndex: i32, count: i32, comparisonType: crate::System::StringComparison) -> i32 = "LastIndexOf";
            inst fn MakeSeparatorList_Il2CppArray_ByRefMut2(separators: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, sepListBuilder: __il::ByRefMut<crate::System::Collections::Generic::ValueListBuilder_1<i32>>, lengthListBuilder: __il::ByRefMut<crate::System::Collections::Generic::ValueListBuilder_1<i32>>) = "MakeSeparatorList";
            inst fn MakeSeparatorList_Il2CppString1(separator: __il::Gc<__il::Il2CppString>, sepListBuilder: __il::ByRefMut<crate::System::Collections::Generic::ValueListBuilder_1<i32>>) = "MakeSeparatorList";
            inst fn MakeSeparatorList_ReadOnlySpan_1_0(separators: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, sepListBuilder: __il::ByRefMut<crate::System::Collections::Generic::ValueListBuilder_1<i32>>) = "MakeSeparatorList";
            ctor fn New_Il2CppArray0(value: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>);
            ctor fn New_Il2CppArray_i32_i32_1(value: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32, length: i32);
            ctor fn New_Il2CppChar_i32_5(c: __il::Il2CppChar, count: i32);
            ctor fn New_Il2CppObject_i32_i32_2(value: __il::Gc<__il::Il2CppObject>, startIndex: i32, length: i32);
            ctor fn New_Il2CppObject_i32_i32_3(value: __il::Gc<__il::Il2CppObject>, startIndex: i32, length: i32);
            ctor fn New_Il2CppObject_i32_i32_Encoding4(value: __il::Gc<__il::Il2CppObject>, startIndex: i32, length: i32, enc: __il::Gc<crate::System::Text::Encoding>);
            ctor fn New_ReadOnlySpan_1_6(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>);
            inst fn Normalize(normalizationForm: crate::System::Text::NormalizationForm) -> __il::Gc<__il::Il2CppString>;
            inst fn PadLeft_Il2CppChar1(totalWidth: i32, paddingChar: __il::Il2CppChar) -> __il::Gc<__il::Il2CppString> = "PadLeft";
            inst fn PadLeft_i32_0(totalWidth: i32) -> __il::Gc<__il::Il2CppString> = "PadLeft";
            inst fn PadRight(totalWidth: i32, paddingChar: __il::Il2CppChar) -> __il::Gc<__il::Il2CppString>;
            inst fn Remove_i32_0(startIndex: i32, count: i32) -> __il::Gc<__il::Il2CppString> = "Remove";
            inst fn Remove_i32_1(startIndex: i32) -> __il::Gc<__il::Il2CppString> = "Remove";
            inst fn ReplaceHelper(oldValueLength: i32, newValue: __il::Gc<__il::Il2CppString>, indices: crate::System::ReadOnlySpan_1<i32>) -> __il::Gc<__il::Il2CppString>;
            inst fn Replace_Il2CppChar_Il2CppChar0(oldChar: __il::Il2CppChar, newChar: __il::Il2CppChar) -> __il::Gc<__il::Il2CppString> = "Replace";
            inst fn Replace_Il2CppString_Il2CppString1(oldValue: __il::Gc<__il::Il2CppString>, newValue: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "Replace";
            static fn SetCharBit(charMap: __il::Gc<__il::Il2CppObject>, value: u8);
            inst fn SplitInternal_Il2CppString_Il2CppArray_i32_StringSplitOptions1(separator: __il::Gc<__il::Il2CppString>, separators: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, count: i32, options: crate::System::StringSplitOptions) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "SplitInternal";
            inst fn SplitInternal_Il2CppString_i32_StringSplitOptions2(separator: __il::Gc<__il::Il2CppString>, count: i32, options: crate::System::StringSplitOptions) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "SplitInternal";
            inst fn SplitInternal_ReadOnlySpan_1_i32_StringSplitOptions0(separators: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, count: i32, options: crate::System::StringSplitOptions) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "SplitInternal";
            inst fn SplitKeepEmptyEntries(sepList: crate::System::ReadOnlySpan_1<i32>, lengthList: crate::System::ReadOnlySpan_1<i32>, defaultLength: i32, count: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn SplitOmitEmptyEntries(sepList: crate::System::ReadOnlySpan_1<i32>, lengthList: crate::System::ReadOnlySpan_1<i32>, defaultLength: i32, count: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn Split_Il2CppArray1(separator: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "Split";
            inst fn Split_Il2CppArray_StringSplitOptions3(separator: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, options: crate::System::StringSplitOptions) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "Split";
            inst fn Split_Il2CppArray_StringSplitOptions5(separator: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, options: crate::System::StringSplitOptions) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "Split";
            inst fn Split_Il2CppArray_i32_2(separator: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, count: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "Split";
            inst fn Split_Il2CppChar_StringSplitOptions0(separator: __il::Il2CppChar, options: crate::System::StringSplitOptions) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "Split";
            inst fn Split_Il2CppString_StringSplitOptions4(separator: __il::Gc<__il::Il2CppString>, options: crate::System::StringSplitOptions) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "Split";
            inst fn StartsWithOrdinalUnchecked(value: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn StartsWith_Il2CppChar3(value: __il::Il2CppChar) -> bool = "StartsWith";
            inst fn StartsWith_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> bool = "StartsWith";
            inst fn StartsWith_Il2CppString_StringComparison1(value: __il::Gc<__il::Il2CppString>, comparisonType: crate::System::StringComparison) -> bool = "StartsWith";
            inst fn StartsWith_Il2CppString__cordl_bool_CultureInfo2(value: __il::Gc<__il::Il2CppString>, ignoreCase: bool, culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> bool = "StartsWith";
            inst fn Substring_i32_0(startIndex: i32) -> __il::Gc<__il::Il2CppString> = "Substring";
            inst fn Substring_i32_1(startIndex: i32, length: i32) -> __il::Gc<__il::Il2CppString> = "Substring";
            inst fn System_Collections_Generic_IEnumerable_System_Char__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Il2CppChar>> = "System.Collections.Generic.IEnumerable<System.Char>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn System_IConvertible_ToBoolean(provider: __il::Gc<crate::System::IFormatProvider>) -> bool = "System.IConvertible.ToBoolean";
            inst fn System_IConvertible_ToByte(provider: __il::Gc<crate::System::IFormatProvider>) -> u8 = "System.IConvertible.ToByte";
            inst fn System_IConvertible_ToChar(provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Il2CppChar = "System.IConvertible.ToChar";
            inst fn System_IConvertible_ToDateTime(provider: __il::Gc<crate::System::IFormatProvider>) -> crate::System::DateTime = "System.IConvertible.ToDateTime";
            inst fn System_IConvertible_ToDecimal(provider: __il::Gc<crate::System::IFormatProvider>) -> crate::System::Decimal = "System.IConvertible.ToDecimal";
            inst fn System_IConvertible_ToDouble(provider: __il::Gc<crate::System::IFormatProvider>) -> f64 = "System.IConvertible.ToDouble";
            inst fn System_IConvertible_ToInt16(provider: __il::Gc<crate::System::IFormatProvider>) -> i16 = "System.IConvertible.ToInt16";
            inst fn System_IConvertible_ToInt32(provider: __il::Gc<crate::System::IFormatProvider>) -> i32 = "System.IConvertible.ToInt32";
            inst fn System_IConvertible_ToInt64(provider: __il::Gc<crate::System::IFormatProvider>) -> i64 = "System.IConvertible.ToInt64";
            inst fn System_IConvertible_ToSByte(provider: __il::Gc<crate::System::IFormatProvider>) -> i8 = "System.IConvertible.ToSByte";
            inst fn System_IConvertible_ToSingle(provider: __il::Gc<crate::System::IFormatProvider>) -> f32 = "System.IConvertible.ToSingle";
            inst fn System_IConvertible_ToType(_cordl_type: __il::Gc<crate::System::Type>, provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppObject> = "System.IConvertible.ToType";
            inst fn System_IConvertible_ToUInt16(provider: __il::Gc<crate::System::IFormatProvider>) -> u16 = "System.IConvertible.ToUInt16";
            inst fn System_IConvertible_ToUInt32(provider: __il::Gc<crate::System::IFormatProvider>) -> u32 = "System.IConvertible.ToUInt32";
            inst fn System_IConvertible_ToUInt64(provider: __il::Gc<crate::System::IFormatProvider>) -> u64 = "System.IConvertible.ToUInt64";
            inst fn ToCharArray() -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
            inst fn ToLowerInvariant() -> __il::Gc<__il::Il2CppString>;
            inst fn ToLower_0() -> __il::Gc<__il::Il2CppString> = "ToLower";
            inst fn ToLower_CultureInfo1(culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<__il::Il2CppString> = "ToLower";
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_IFormatProvider1(provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToUpperInvariant() -> __il::Gc<__il::Il2CppString>;
            inst fn ToUpper_0() -> __il::Gc<__il::Il2CppString> = "ToUpper";
            inst fn ToUpper_CultureInfo1(culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<__il::Il2CppString> = "ToUpper";
            inst fn TrimEnd_0() -> __il::Gc<__il::Il2CppString> = "TrimEnd";
            inst fn TrimEnd_Il2CppArray2(trimChars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<__il::Il2CppString> = "TrimEnd";
            inst fn TrimEnd_Il2CppChar1(trimChar: __il::Il2CppChar) -> __il::Gc<__il::Il2CppString> = "TrimEnd";
            inst fn TrimHelper(trimChars: __il::Gc<__il::Il2CppObject>, trimCharsLength: i32, trimType: crate::System::String_TrimType) -> __il::Gc<__il::Il2CppString>;
            inst fn TrimStart_0() -> __il::Gc<__il::Il2CppString> = "TrimStart";
            inst fn TrimStart_Il2CppArray2(trimChars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<__il::Il2CppString> = "TrimStart";
            inst fn TrimStart_Il2CppChar1(trimChar: __il::Il2CppChar) -> __il::Gc<__il::Il2CppString> = "TrimStart";
            inst fn TrimWhiteSpaceHelper(trimType: crate::System::String_TrimType) -> __il::Gc<__il::Il2CppString>;
            inst fn Trim_0() -> __il::Gc<__il::Il2CppString> = "Trim";
            inst fn Trim_Il2CppArray2(trimChars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<__il::Il2CppString> = "Trim";
            inst fn Trim_Il2CppChar1(trimChar: __il::Il2CppChar) -> __il::Gc<__il::Il2CppString> = "Trim";
            static fn _cordl_bzero(dest: __il::Gc<__il::Il2CppObject>, len: i32) = "bzero";
            inst fn _ctor_Il2CppArray0(value: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_i32_1(value: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32, length: i32) = ".ctor";
            inst fn _ctor_Il2CppChar_i32_5(c: __il::Il2CppChar, count: i32) = ".ctor";
            inst fn _ctor_Il2CppObject_i32_i32_2(value: __il::Gc<__il::Il2CppObject>, startIndex: i32, length: i32) = ".ctor";
            inst fn _ctor_Il2CppObject_i32_i32_3(value: __il::Gc<__il::Il2CppObject>, startIndex: i32, length: i32) = ".ctor";
            inst fn _ctor_Il2CppObject_i32_i32_Encoding4(value: __il::Gc<__il::Il2CppObject>, startIndex: i32, length: i32, enc: __il::Gc<crate::System::Text::Encoding>) = ".ctor";
            inst fn _ctor_ReadOnlySpan_1_6(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) = ".ctor";
            static fn bzero_aligned_1(dest: __il::Gc<__il::Il2CppObject>, len: i32);
            static fn bzero_aligned_2(dest: __il::Gc<__il::Il2CppObject>, len: i32);
            static fn bzero_aligned_4(dest: __il::Gc<__il::Il2CppObject>, len: i32);
            static fn bzero_aligned_8(dest: __il::Gc<__il::Il2CppObject>, len: i32);
            inst fn get_Chars(index: i32) -> __il::Il2CppChar;
            inst fn get_Length() -> i32;
            static fn memcpy(dest: __il::Gc<__il::Il2CppObject>, src: __il::Gc<__il::Il2CppObject>, _cordl_size: i32);
            static fn memcpy_aligned_1(dest: __il::Gc<__il::Il2CppObject>, src: __il::Gc<__il::Il2CppObject>, _cordl_size: i32);
            static fn memcpy_aligned_2(dest: __il::Gc<__il::Il2CppObject>, src: __il::Gc<__il::Il2CppObject>, _cordl_size: i32);
            static fn memcpy_aligned_4(dest: __il::Gc<__il::Il2CppObject>, src: __il::Gc<__il::Il2CppObject>, _cordl_size: i32);
            static fn memcpy_aligned_8(dest: __il::Gc<__il::Il2CppObject>, src: __il::Gc<__il::Il2CppObject>, _cordl_size: i32);
            static fn memset(dest: __il::Gc<__il::Il2CppObject>, val: i32, len: i32);
            static fn op_Equality(a: __il::Gc<__il::Il2CppString>, b: __il::Gc<__il::Il2CppString>) -> bool;
            static fn op_Implicit(value: __il::Gc<__il::Il2CppString>) -> crate::System::ReadOnlySpan_1<__il::Il2CppChar>;
            static fn op_Inequality(a: __il::Gc<__il::Il2CppString>, b: __il::Gc<__il::Il2CppString>) -> bool;
            static fn wcslen(ptr: __il::Gc<__il::Il2CppObject>) -> i32;
            static fn wstrcpy(dmem: __il::Gc<__il::Il2CppObject>, smem: __il::Gc<__il::Il2CppObject>, charCount: i32);
        }
    }
}
#[cfg(feature = "cordl_class_System+String+ProbabilisticMap")]
cordl_type! {
    #[il2cpp("System", "String/ProbabilisticMap", feature = "System+String+ProbabilisticMap")]
    struct String_ProbabilisticMap, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<32, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_System+String+TrimType")]
cordl_type! {
    #[il2cpp("System", "String/TrimType")]
    enum String_TrimType: i32 {
        Both = 2i32,
        Head = 0i32,
        Tail = 1i32,
    }
}
