use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JValue")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "JValue", feature = "Newtonsoft+Json+Linq+JValue")]
    class JValue: crate::Newtonsoft::Json::Linq::JToken {
        implements {
            crate::System::IComparable,
            crate::System::IComparable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JValue>>,
            crate::System::IConvertible,
            crate::System::IEquatable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JValue>>,
            crate::System::IFormattable,
        }
        fields {
            pub _valueType: crate::Newtonsoft::Json::Linq::JTokenType,
            pub _value: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "Newtonsoft+Json+Linq+JValue+JValueDynamicProxy")]
            pub JValueDynamicProxy = crate::Newtonsoft::Json::Linq::JValue_JValueDynamicProxy;
        }
        methods {
            virtual(13) fn CloneToken(settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonCloneSettings>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            static fn Compare(valueType: crate::Newtonsoft::Json::Linq::JTokenType, objA: __il::Gc<__il::Il2CppObject>, objB: __il::Gc<__il::Il2CppObject>) -> i32;
            static fn CompareBigInteger(i1: crate::System::Numerics::BigInteger, i2: __il::Gc<__il::Il2CppObject>) -> i32;
            static fn CompareFloat(objA: __il::Gc<__il::Il2CppObject>, objB: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn CompareTo(obj: __il::Gc<crate::Newtonsoft::Json::Linq::JValue>) -> i32;
            static fn CreateComment(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JValue>;
            static fn CreateNull() -> __il::Gc<crate::Newtonsoft::Json::Linq::JValue>;
            static fn CreateString(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JValue>;
            static fn CreateUndefined() -> __il::Gc<crate::Newtonsoft::Json::Linq::JValue>;
            virtual(14) fn DeepEquals(node: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> bool;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_JValue0(other: __il::Gc<crate::Newtonsoft::Json::Linq::JValue>) -> bool = "Equals";
            virtual(25) fn GetDeepHashCode() -> i32;
            virtual(2) fn GetHashCode() -> i32;
            virtual(26) fn GetMetaObject(parameter: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            static fn GetStringValueType(current: crate::System::Nullable_1<crate::Newtonsoft::Json::Linq::JTokenType>) -> crate::Newtonsoft::Json::Linq::JTokenType;
            static fn GetValueType(current: crate::System::Nullable_1<crate::Newtonsoft::Json::Linq::JTokenType>, value: __il::Gc<__il::Il2CppObject>) -> crate::Newtonsoft::Json::Linq::JTokenType;
            ctor fn New_DateTime9(value: crate::System::DateTime);
            ctor fn New_DateTimeOffset10(value: crate::System::DateTimeOffset);
            ctor fn New_Decimal4(value: crate::System::Decimal);
            ctor fn New_Guid13(value: crate::System::Guid);
            ctor fn New_Il2CppChar5(value: __il::Il2CppChar);
            ctor fn New_Il2CppObject16(value: __il::Gc<__il::Il2CppObject>);
            ctor fn New_Il2CppObject_JTokenType0(value: __il::Gc<__il::Il2CppObject>, _cordl_type: crate::Newtonsoft::Json::Linq::JTokenType);
            ctor fn New_Il2CppString12(value: __il::Gc<__il::Il2CppString>);
            ctor fn New_JValue2(other: __il::Gc<crate::Newtonsoft::Json::Linq::JValue>);
            ctor fn New_JValue_JsonCloneSettings1(other: __il::Gc<crate::Newtonsoft::Json::Linq::JValue>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonCloneSettings>);
            ctor fn New_TimeSpan15(value: crate::System::TimeSpan);
            ctor fn New_Uri14(value: __il::Gc<crate::System::Uri>);
            ctor fn New__cordl_bool11(value: bool);
            ctor fn New_f32_8(value: f32);
            ctor fn New_f64_7(value: f64);
            ctor fn New_i64_3(value: i64);
            ctor fn New_u64_6(value: u64);
            static fn Operation(operation: crate::System::Linq::Expressions::ExpressionType, objA: __il::Gc<__il::Il2CppObject>, objB: __il::Gc<__il::Il2CppObject>, result: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            inst fn System_IComparable_CompareTo(obj: __il::Gc<__il::Il2CppObject>) -> i32 = "System.IComparable.CompareTo";
            inst fn System_IConvertible_GetTypeCode() -> crate::System::TypeCode = "System.IConvertible.GetTypeCode";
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
            inst fn System_IConvertible_ToType(conversionType: __il::Gc<crate::System::Type>, provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppObject> = "System.IConvertible.ToType";
            inst fn System_IConvertible_ToUInt16(provider: __il::Gc<crate::System::IFormatProvider>) -> u16 = "System.IConvertible.ToUInt16";
            inst fn System_IConvertible_ToUInt32(provider: __il::Gc<crate::System::IFormatProvider>) -> u32 = "System.IConvertible.ToUInt32";
            inst fn System_IConvertible_ToUInt64(provider: __il::Gc<crate::System::IFormatProvider>) -> u64 = "System.IConvertible.ToUInt64";
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_IFormatProvider2(formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString1(format: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider3(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ValuesEquals(v1: __il::Gc<crate::Newtonsoft::Json::Linq::JValue>, v2: __il::Gc<crate::Newtonsoft::Json::Linq::JValue>) -> bool;
            virtual(24) fn WriteTo(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, converters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>>);
            virtual(12) fn WriteToAsync(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, cancellationToken: crate::System::Threading::CancellationToken, converters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor_DateTime9(value: crate::System::DateTime) = ".ctor";
            inst fn _ctor_DateTimeOffset10(value: crate::System::DateTimeOffset) = ".ctor";
            inst fn _ctor_Decimal4(value: crate::System::Decimal) = ".ctor";
            inst fn _ctor_Guid13(value: crate::System::Guid) = ".ctor";
            inst fn _ctor_Il2CppChar5(value: __il::Il2CppChar) = ".ctor";
            inst fn _ctor_Il2CppObject16(value: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_Il2CppObject_JTokenType0(value: __il::Gc<__il::Il2CppObject>, _cordl_type: crate::Newtonsoft::Json::Linq::JTokenType) = ".ctor";
            inst fn _ctor_Il2CppString12(value: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_JValue2(other: __il::Gc<crate::Newtonsoft::Json::Linq::JValue>) = ".ctor";
            inst fn _ctor_JValue_JsonCloneSettings1(other: __il::Gc<crate::Newtonsoft::Json::Linq::JValue>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonCloneSettings>) = ".ctor";
            inst fn _ctor_TimeSpan15(value: crate::System::TimeSpan) = ".ctor";
            inst fn _ctor_Uri14(value: __il::Gc<crate::System::Uri>) = ".ctor";
            inst fn _ctor__cordl_bool11(value: bool) = ".ctor";
            inst fn _ctor_f32_8(value: f32) = ".ctor";
            inst fn _ctor_f64_7(value: f64) = ".ctor";
            inst fn _ctor_i64_3(value: i64) = ".ctor";
            inst fn _ctor_u64_6(value: u64) = ".ctor";
            virtual(16) fn get_HasValues() -> bool;
            virtual(15) fn get_Type() -> crate::Newtonsoft::Json::Linq::JTokenType;
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
            inst fn set_Value(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JValue+JValueDynamicProxy")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "JValue/JValueDynamicProxy", feature = "Newtonsoft+Json+Linq+JValue+JValueDynamicProxy")]
    class JValue_JValueDynamicProxy: crate::Newtonsoft::Json::Utilities::DynamicProxy_1<__il::Gc<crate::Newtonsoft::Json::Linq::JValue>> {
        methods {
            ctor fn New();
            virtual(5) fn TryBinaryOperation(instance: __il::Gc<crate::Newtonsoft::Json::Linq::JValue>, binder: __il::Gc<crate::System::Dynamic::BinaryOperationBinder>, arg: __il::Gc<__il::Il2CppObject>, result: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            virtual(6) fn TryConvert(instance: __il::Gc<crate::Newtonsoft::Json::Linq::JValue>, binder: __il::Gc<crate::System::Dynamic::ConvertBinder>, result: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
