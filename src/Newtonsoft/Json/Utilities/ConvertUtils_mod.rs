use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+ConvertUtils")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "ConvertUtils", feature = "Newtonsoft+Json+Utilities+ConvertUtils")]
    class ConvertUtils: __il::Il2CppObject {
        types {
            #[cfg(feature = "Newtonsoft+Json+Utilities+ConvertUtils+ConvertResult")]
            pub ConvertResult = crate::Newtonsoft::Json::Utilities::ConvertUtils_ConvertResult;
        }
        methods {
            static fn Convert(initialValue: __il::Gc<__il::Il2CppObject>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, targetType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            static fn ConvertOrCast(initialValue: __il::Gc<__il::Il2CppObject>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, targetType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            static fn CreateCastConverter(t: crate::Newtonsoft::Json::Utilities::StructMultiKey_2<__il::Gc<crate::System::Type>, __il::Gc<crate::System::Type>>) -> __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>;
            static fn DecimalTryParse(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, start: i32, length: i32, value: __il::ByRefMut<crate::System::Decimal>) -> crate::Newtonsoft::Json::Utilities::ParseResult;
            static fn EnsureTypeAssignable(value: __il::Gc<__il::Il2CppObject>, initialType: __il::Gc<crate::System::Type>, targetType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            static fn FromBigInteger(i: crate::System::Numerics::BigInteger, targetType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetTypeCode_ByRefMut1(t: __il::Gc<crate::System::Type>, isEnum: __il::ByRefMut<bool>) -> crate::Newtonsoft::Json::Utilities::PrimitiveTypeCode = "GetTypeCode";
            static fn GetTypeCode_Type0(t: __il::Gc<crate::System::Type>) -> crate::Newtonsoft::Json::Utilities::PrimitiveTypeCode = "GetTypeCode";
            static fn GetTypeInformation(convertable: __il::Gc<crate::System::IConvertible>) -> __il::Gc<crate::Newtonsoft::Json::Utilities::TypeInformation>;
            static fn Int32TryParse(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, start: i32, length: i32, value: __il::ByRefMut<i32>) -> crate::Newtonsoft::Json::Utilities::ParseResult;
            static fn Int64TryParse(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, start: i32, length: i32, value: __il::ByRefMut<i64>) -> crate::Newtonsoft::Json::Utilities::ParseResult;
            static fn IsConvertible(t: __il::Gc<crate::System::Type>) -> bool;
            static fn IsInteger(value: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn ParseTimeSpan(input: __il::Gc<__il::Il2CppString>) -> crate::System::TimeSpan;
            static fn ToBigInteger(value: __il::Gc<__il::Il2CppObject>) -> crate::System::Numerics::BigInteger;
            static fn TryConvert(initialValue: __il::Gc<__il::Il2CppObject>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, targetType: __il::Gc<crate::System::Type>, value: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            static fn TryConvertGuid(s: __il::Gc<__il::Il2CppString>, g: __il::ByRefMut<crate::System::Guid>) -> bool;
            static fn TryConvertInternal(initialValue: __il::Gc<__il::Il2CppObject>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, targetType: __il::Gc<crate::System::Type>, value: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> crate::Newtonsoft::Json::Utilities::ConvertUtils_ConvertResult;
            static fn TryHexTextToInt(text: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, start: i32, end: i32, value: __il::ByRefMut<i32>) -> bool;
            static fn VersionTryParse(input: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<__il::Gc<crate::System::Version>>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+ConvertUtils+ConvertResult")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "ConvertUtils/ConvertResult")]
    enum ConvertUtils_ConvertResult: i32 {
        CannotConvertNull = 1i32,
        NoValidConversion = 3i32,
        NotInstantiableType = 2i32,
        Success = 0i32,
    }
}
