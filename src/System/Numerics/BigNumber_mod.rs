use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Numerics+BigNumber")]
cordl_type! {
    #[il2cpp("System.Numerics", "BigNumber", feature = "System+Numerics+BigNumber")]
    class BigNumber: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Numerics+BigNumber+BigNumberBuffer")]
            pub BigNumberBuffer = crate::System::Numerics::BigNumber_BigNumberBuffer;
        }
        methods {
            static fn FormatBigIntegerToHex(targetSpan: bool, value: crate::System::Numerics::BigInteger, format: __il::Il2CppChar, digits: i32, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>, spanSuccess: __il::ByRefMut<bool>) -> __il::Gc<__il::Il2CppString>;
            static fn FormatBigInteger_BigInteger_Il2CppString_NumberFormatInfo0(value: crate::System::Numerics::BigInteger, format: __il::Gc<__il::Il2CppString>, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>) -> __il::Gc<__il::Il2CppString> = "FormatBigInteger";
            static fn FormatBigInteger__cordl_bool_BigInteger_Il2CppString_ReadOnlySpan_1_NumberFormatInfo_Span_1_ByRefMut_ByRefMut1(targetSpan: bool, value: crate::System::Numerics::BigInteger, formatString: __il::Gc<__il::Il2CppString>, formatSpan: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>, spanSuccess: __il::ByRefMut<bool>) -> __il::Gc<__il::Il2CppString> = "FormatBigInteger";
            static fn HexNumberToBigInteger(number: __il::ByRefMut<crate::System::Numerics::BigNumber_BigNumberBuffer>, value: __il::ByRefMut<crate::System::Numerics::BigInteger>) -> bool;
            static fn NumberToBigInteger(number: __il::ByRefMut<crate::System::Numerics::BigNumber_BigNumberBuffer>, value: __il::ByRefMut<crate::System::Numerics::BigInteger>) -> bool;
            static fn ParseBigInteger_Il2CppString0(value: __il::Gc<__il::Il2CppString>, style: crate::System::Globalization::NumberStyles, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>) -> crate::System::Numerics::BigInteger = "ParseBigInteger";
            static fn ParseBigInteger_ReadOnlySpan_1_1(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, style: crate::System::Globalization::NumberStyles, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>) -> crate::System::Numerics::BigInteger = "ParseBigInteger";
            static fn ParseFormatSpecifier(format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, digits: __il::ByRefMut<i32>) -> __il::Il2CppChar;
            static fn TryParseBigInteger(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, style: crate::System::Globalization::NumberStyles, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, result: __il::ByRefMut<crate::System::Numerics::BigInteger>) -> bool;
            static fn TryValidateParseStyleInteger(style: crate::System::Globalization::NumberStyles, e: __il::ByRefMut<__il::Gc<crate::System::ArgumentException>>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Numerics+BigNumber+BigNumberBuffer")]
cordl_type! {
    #[il2cpp("System.Numerics", "BigNumber/BigNumberBuffer", feature = "System+Numerics+BigNumber+BigNumberBuffer")]
    struct BigNumber_BigNumberBuffer {
        fields {
            pub digits: __il::Gc<crate::System::Text::StringBuilder>,
            pub precision: i32,
            pub scale: i32,
            pub sign: bool,
        }
        methods {
            static fn Create() -> crate::System::Numerics::BigNumber_BigNumberBuffer;
        }
    }
}
