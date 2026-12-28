use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Guid")]
cordl_type! {
    #[il2cpp("System", "Guid", feature = "System+Guid")]
    struct Guid {
        implements {
            crate::System::IComparable,
            crate::System::IComparable_1<crate::System::Guid>,
            crate::System::IEquatable_1<crate::System::Guid>,
            crate::System::IFormattable,
            crate::System::ISpanFormattable,
        }
        fields {
            pub _a: i32,
            pub _b: i16,
            pub _c: i16,
            pub _d: u8,
            pub _e: u8,
            pub _f: u8,
            pub _g: u8,
            pub _h: u8,
            pub _i: u8,
            pub _j: u8,
            pub _k: u8,
        }
        types {
            #[cfg(feature = "System+Guid+GuidParseThrowStyle")]
            pub GuidParseThrowStyle = crate::System::Guid_GuidParseThrowStyle;
            #[cfg(feature = "System+Guid+GuidResult")]
            pub GuidResult = crate::System::Guid_GuidResult;
            #[cfg(feature = "System+Guid+GuidStyles")]
            pub GuidStyles = crate::System::Guid_GuidStyles;
            #[cfg(feature = "System+Guid+ParseFailureKind")]
            pub ParseFailureKind = crate::System::Guid_ParseFailureKind;
        }
        methods {
            inst fn CompareTo_Guid1(value: crate::System::Guid) -> i32 = "CompareTo";
            inst fn CompareTo_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareTo";
            static fn EatAllWhitespace(str: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> crate::System::ReadOnlySpan_1<__il::Il2CppChar>;
            inst fn Equals_Guid1(g: crate::System::Guid) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetResult(me: u32, them: u32) -> i32;
            static fn HexToChar(a: i32) -> __il::Il2CppChar;
            static fn HexsToChars(guidChars: __il::Gc<__il::Il2CppObject>, a: i32, b: i32) -> i32;
            static fn HexsToCharsHexOutput(guidChars: __il::Gc<__il::Il2CppObject>, a: i32, b: i32) -> i32;
            static fn IsHexPrefix(str: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, i: i32) -> bool;
            static fn NewGuid() -> crate::System::Guid;
            static fn Parse_Il2CppString0(input: __il::Gc<__il::Il2CppString>) -> crate::System::Guid = "Parse";
            static fn Parse_ReadOnlySpan_1_1(input: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> crate::System::Guid = "Parse";
            static fn StringToInt_ByRefMut_i32_ByRefMut1(str: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, parsePos: __il::ByRefMut<i32>, requiredLength: i32, flags: i32, result: __il::ByRefMut<i32>, parseResult: __il::ByRefMut<crate::System::Guid_GuidResult>) -> bool = "StringToInt";
            static fn StringToInt_i32_ByRefMut0(str: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, requiredLength: i32, flags: i32, result: __il::ByRefMut<i32>, parseResult: __il::ByRefMut<crate::System::Guid_GuidResult>) -> bool = "StringToInt";
            static fn StringToLong(str: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, parsePos: __il::ByRefMut<i32>, flags: i32, result: __il::ByRefMut<i64>, parseResult: __il::ByRefMut<crate::System::Guid_GuidResult>) -> bool;
            static fn StringToShort_ByRefMut_i32_ByRefMut1(str: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, parsePos: __il::ByRefMut<i32>, requiredLength: i32, flags: i32, result: __il::ByRefMut<i16>, parseResult: __il::ByRefMut<crate::System::Guid_GuidResult>) -> bool = "StringToShort";
            static fn StringToShort_i32_ByRefMut0(str: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, requiredLength: i32, flags: i32, result: __il::ByRefMut<i16>, parseResult: __il::ByRefMut<crate::System::Guid_GuidResult>) -> bool = "StringToShort";
            inst fn System_ISpanFormattable_TryFormat(destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, provider: __il::Gc<crate::System::IFormatProvider>) -> bool = "System.ISpanFormattable.TryFormat";
            inst fn ToByteArray() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString1(format: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider2(format: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn TryFormat(destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> bool;
            static fn TryParseExact_Il2CppString_Il2CppString0(input: __il::Gc<__il::Il2CppString>, format: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<crate::System::Guid>) -> bool = "TryParseExact";
            static fn TryParseExact_ReadOnlySpan_1_ReadOnlySpan_1_1(input: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, result: __il::ByRefMut<crate::System::Guid>) -> bool = "TryParseExact";
            static fn TryParseGuid(guidString: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, flags: crate::System::Guid_GuidStyles, result: __il::ByRefMut<crate::System::Guid_GuidResult>) -> bool;
            static fn TryParseGuidWithDashes(guidString: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, result: __il::ByRefMut<crate::System::Guid_GuidResult>) -> bool;
            static fn TryParseGuidWithHexPrefix(guidString: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, result: __il::ByRefMut<crate::System::Guid_GuidResult>) -> bool;
            static fn TryParseGuidWithNoStyle(guidString: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, result: __il::ByRefMut<crate::System::Guid_GuidResult>) -> bool;
            static fn TryParse_Il2CppString0(input: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<crate::System::Guid>) -> bool = "TryParse";
            static fn TryParse_ReadOnlySpan_1_1(input: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, result: __il::ByRefMut<crate::System::Guid>) -> bool = "TryParse";
            inst fn WriteByteHelper(destination: crate::System::Span_1<u8>);
            inst fn _ctor_Il2CppArray0(b: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppString3(g: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_ReadOnlySpan_1_1(b: crate::System::ReadOnlySpan_1<u8>) = ".ctor";
            inst fn _ctor_i32_i16_i16_u8_u8_u8_u8_u8_u8_u8_u8_2(a: i32, b: i16, c: i16, d: u8, e: u8, f: u8, g: u8, h: u8, i: u8, j: u8, k: u8) = ".ctor";
            static fn op_Equality(a: crate::System::Guid, b: crate::System::Guid) -> bool;
            static fn op_Inequality(a: crate::System::Guid, b: crate::System::Guid) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Guid+GuidParseThrowStyle")]
cordl_type! {
    #[il2cpp("System", "Guid/GuidParseThrowStyle")]
    enum Guid_GuidParseThrowStyle: i32 {
        None = 0i32,
        All = 1i32,
        AllButOverflow = 2i32,
    }
}
#[cfg(feature = "cordl_class_System+Guid+GuidResult")]
cordl_type! {
    #[il2cpp("System", "Guid/GuidResult", feature = "System+Guid+GuidResult")]
    struct Guid_GuidResult {
        fields {
            pub _parsedGuid: crate::System::Guid,
            pub _throwStyle: crate::System::Guid_GuidParseThrowStyle,
            pub _failure: crate::System::Guid_ParseFailureKind,
            pub _failureMessageID: __il::Gc<__il::Il2CppString>,
            pub _failureMessageFormatArgument: __il::Gc<__il::Il2CppObject>,
            pub _failureArgumentName: __il::Gc<__il::Il2CppString>,
            pub _innerException: __il::Gc<crate::System::Exception>,
        }
        methods {
            inst fn GetGuidParseException() -> __il::Gc<crate::System::Exception>;
            inst fn Init(canThrow: crate::System::Guid_GuidParseThrowStyle);
            inst fn SetFailure_Exception0(nativeException: __il::Gc<crate::System::Exception>) = "SetFailure";
            inst fn SetFailure_Guid_ParseFailureKind_Il2CppString1(failure: crate::System::Guid_ParseFailureKind, failureMessageID: __il::Gc<__il::Il2CppString>) = "SetFailure";
            inst fn SetFailure_Guid_ParseFailureKind_Il2CppString_Il2CppObject2(failure: crate::System::Guid_ParseFailureKind, failureMessageID: __il::Gc<__il::Il2CppString>, failureMessageFormatArgument: __il::Gc<__il::Il2CppObject>) = "SetFailure";
            inst fn SetFailure_Guid_ParseFailureKind_Il2CppString_Il2CppObject_Il2CppString_Exception3(failure: crate::System::Guid_ParseFailureKind, failureMessageID: __il::Gc<__il::Il2CppString>, failureMessageFormatArgument: __il::Gc<__il::Il2CppObject>, failureArgumentName: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = "SetFailure";
        }
    }
}
#[cfg(feature = "cordl_class_System+Guid+GuidStyles")]
cordl_type! {
    #[il2cpp("System", "Guid/GuidStyles")]
    enum Guid_GuidStyles: i32 {
        None = 0i32,
        AllowParenthesis = 1i32,
        AllowBraces = 2i32,
        AllowDashes = 4i32,
        AllowHexPrefix = 8i32,
        Any = 15i32,
        RequireParenthesis = 16i32,
        RequireBraces = 32i32,
        DigitFormat = 64i32,
        ParenthesisFormat = 80i32,
        BraceFormat = 96i32,
        RequireHexPrefix = 128i32,
        HexFormat = 160i32,
        ;
        NumberFormat = None,
        RequireDashes = DigitFormat,
    }
}
#[cfg(feature = "cordl_class_System+Guid+ParseFailureKind")]
cordl_type! {
    #[il2cpp("System", "Guid/ParseFailureKind")]
    enum Guid_ParseFailureKind: i32 {
        None = 0i32,
        ArgumentNull = 1i32,
        Format = 2i32,
        FormatWithParameter = 3i32,
        NativeException = 4i32,
        FormatWithInnerException = 5i32,
    }
}
