use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Enum")]
cordl_type! {
    #[il2cpp("System", "Enum", feature = "System+Enum")]
    class Enum: crate::System::ValueType, contract = Enum_Methods {
        implements {
            crate::System::IComparable,
            crate::System::IConvertible,
            crate::System::IFormattable,
        }
        consts {
            enumSeperator: &'static str = ", ";
        }
        types {
            #[cfg(feature = "System+Enum+EnumResult")]
            pub EnumResult = crate::System::Enum_EnumResult;
            #[cfg(feature = "System+Enum+ParseFailureKind")]
            pub ParseFailureKind = crate::System::Enum_ParseFailureKind;
            #[cfg(feature = "System+Enum+ValuesAndNames")]
            pub ValuesAndNames = crate::System::Enum_ValuesAndNames;
        }
        methods {
            inst fn CompareTo(target: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn Format(enumType: __il::Gc<crate::System::Type>, value: __il::Gc<__il::Il2CppObject>, format: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetCachedValuesAndNames(enumType: __il::Gc<crate::System::RuntimeType>, getNames: bool) -> __il::Gc<crate::System::Enum_ValuesAndNames>;
            static fn GetEnumValuesAndNames(enumType: __il::Gc<crate::System::RuntimeType>, values: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u64>>>, names: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetName(enumType: __il::Gc<crate::System::Type>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            static fn GetNames(enumType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn GetTypeCode() -> crate::System::TypeCode;
            static fn GetUnderlyingType(enumType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            inst fn GetValue() -> __il::Gc<__il::Il2CppObject>;
            static fn GetValues(enumType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Array>;
            inst fn HasFlag(flag: __il::Gc<crate::System::Enum>) -> bool;
            static fn InternalBoxEnum(enumType: __il::Gc<crate::System::RuntimeType>, value: i64) -> __il::Gc<__il::Il2CppObject>;
            static fn InternalCompareTo(o1: __il::Gc<__il::Il2CppObject>, o2: __il::Gc<__il::Il2CppObject>) -> i32;
            static fn InternalFlagsFormat(eT: __il::Gc<crate::System::RuntimeType>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            static fn InternalFormat(eT: __il::Gc<crate::System::RuntimeType>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            static fn InternalFormattedHexString(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            static fn InternalGetNames(enumType: __il::Gc<crate::System::RuntimeType>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn InternalGetUnderlyingType(enumType: __il::Gc<crate::System::RuntimeType>) -> __il::Gc<crate::System::RuntimeType>;
            static fn InternalGetValues(enumType: __il::Gc<crate::System::RuntimeType>) -> __il::Gc<__il::Il2CppArray<u64>>;
            inst fn InternalHasFlag(flags: __il::Gc<crate::System::Enum>) -> bool;
            static fn IsDefined(enumType: __il::Gc<crate::System::Type>, value: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New();
            static fn Parse_Type_Il2CppString0(enumType: __il::Gc<crate::System::Type>, value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "Parse";
            static fn Parse__cordl_bool1(enumType: __il::Gc<crate::System::Type>, value: __il::Gc<__il::Il2CppString>, ignoreCase: bool) -> __il::Gc<__il::Il2CppObject> = "Parse";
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
            static fn ToObject_Il2CppChar9(enumType: __il::Gc<crate::System::Type>, value: __il::Il2CppChar) -> __il::Gc<__il::Il2CppObject> = "ToObject";
            static fn ToObject_Il2CppObject0(enumType: __il::Gc<crate::System::Type>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject> = "ToObject";
            static fn ToObject__cordl_bool10(enumType: __il::Gc<crate::System::Type>, value: bool) -> __il::Gc<__il::Il2CppObject> = "ToObject";
            static fn ToObject_i16_2(enumType: __il::Gc<crate::System::Type>, value: i16) -> __il::Gc<__il::Il2CppObject> = "ToObject";
            static fn ToObject_i32_3(enumType: __il::Gc<crate::System::Type>, value: i32) -> __il::Gc<__il::Il2CppObject> = "ToObject";
            static fn ToObject_i64_7(enumType: __il::Gc<crate::System::Type>, value: i64) -> __il::Gc<__il::Il2CppObject> = "ToObject";
            static fn ToObject_i8_1(enumType: __il::Gc<crate::System::Type>, value: i8) -> __il::Gc<__il::Il2CppObject> = "ToObject";
            static fn ToObject_u16_5(enumType: __il::Gc<crate::System::Type>, value: u16) -> __il::Gc<__il::Il2CppObject> = "ToObject";
            static fn ToObject_u32_6(enumType: __il::Gc<crate::System::Type>, value: u32) -> __il::Gc<__il::Il2CppObject> = "ToObject";
            static fn ToObject_u64_8(enumType: __il::Gc<crate::System::Type>, value: u64) -> __il::Gc<__il::Il2CppObject> = "ToObject";
            static fn ToObject_u8_4(enumType: __il::Gc<crate::System::Type>, value: u8) -> __il::Gc<__il::Il2CppObject> = "ToObject";
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_IFormatProvider3(provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString2(format: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToUInt64(value: __il::Gc<__il::Il2CppObject>) -> u64;
            static fn TryParseEnum(enumType: __il::Gc<crate::System::Type>, value: __il::Gc<__il::Il2CppString>, ignoreCase: bool, parseResult: __il::ByRefMut<crate::System::Enum_EnumResult>) -> bool;
            static fn TryParse_Il2CppString_ByRefMut0<TEnum>(value: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<TEnum>) -> bool = "TryParse";
            static fn TryParse_Il2CppString__cordl_bool_ByRefMut1<TEnum>(value: __il::Gc<__il::Il2CppString>, ignoreCase: bool, result: __il::ByRefMut<TEnum>) -> bool = "TryParse";
            static fn TryParse_Type_Il2CppString_ByRefMut3(enumType: __il::Gc<crate::System::Type>, value: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool = "TryParse";
            static fn TryParse_Type_Il2CppString__cordl_bool_ByRefMut2(enumType: __il::Gc<crate::System::Type>, value: __il::Gc<__il::Il2CppString>, ignoreCase: bool, result: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool = "TryParse";
            inst fn _ctor() = ".ctor";
            inst fn get_hashcode() -> i32;
            inst fn get_value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Enum+EnumResult")]
cordl_type! {
    #[il2cpp("System", "Enum/EnumResult", feature = "System+Enum+EnumResult")]
    struct Enum_EnumResult {
        fields {
            pub parsedEnum: __il::Gc<__il::Il2CppObject>,
            pub canThrow: bool,
            pub m_failure: crate::System::Enum_ParseFailureKind,
            pub m_failureMessageID: __il::Gc<__il::Il2CppString>,
            pub m_failureParameter: __il::Gc<__il::Il2CppString>,
            pub m_failureMessageFormatArgument: __il::Gc<__il::Il2CppObject>,
            pub m_innerException: __il::Gc<crate::System::Exception>,
        }
        methods {
            inst fn GetEnumParseException() -> __il::Gc<crate::System::Exception>;
            inst fn Init(canMethodThrow: bool);
            inst fn SetFailure_Enum_ParseFailureKind_Il2CppString1(failure: crate::System::Enum_ParseFailureKind, failureParameter: __il::Gc<__il::Il2CppString>) = "SetFailure";
            inst fn SetFailure_Enum_ParseFailureKind_Il2CppString_Il2CppObject2(failure: crate::System::Enum_ParseFailureKind, failureMessageID: __il::Gc<__il::Il2CppString>, failureMessageFormatArgument: __il::Gc<__il::Il2CppObject>) = "SetFailure";
            inst fn SetFailure_Exception0(unhandledException: __il::Gc<crate::System::Exception>) = "SetFailure";
        }
    }
}
#[cfg(feature = "cordl_class_System+Enum+ValuesAndNames")]
cordl_type! {
    #[il2cpp("System", "Enum/ValuesAndNames", feature = "System+Enum+ValuesAndNames")]
    class Enum_ValuesAndNames: __il::Il2CppObject {
        fields {
            pub Values: __il::Gc<__il::Il2CppArray<u64>>,
            pub Names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            ctor fn New(values: __il::Gc<__il::Il2CppArray<u64>>, names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor(values: __il::Gc<__il::Il2CppArray<u64>>, names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
        }
    }
}
