use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+PrimitiveValue")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "PrimitiveValue", feature = "UnityEngine+InputSystem+Utilities+PrimitiveValue")]
    struct PrimitiveValue, default = zeroed {
        implements {
            crate::System::IConvertible,
            crate::System::IEquatable_1<crate::UnityEngine::InputSystem::Utilities::PrimitiveValue>,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<16, u64>,
        }
        accessors {
            safe fn m_Type, set_m_Type: crate::System::TypeCode = 0x0;
            unsafe fn m_BoolValue, set_m_BoolValue: bool = 0x4;
            safe fn m_CharValue, set_m_CharValue: __il::Il2CppChar = 0x4;
            safe fn m_ByteValue, set_m_ByteValue: u8 = 0x4;
            safe fn m_SByteValue, set_m_SByteValue: i8 = 0x4;
            safe fn m_ShortValue, set_m_ShortValue: i16 = 0x4;
            safe fn m_UShortValue, set_m_UShortValue: u16 = 0x4;
            safe fn m_IntValue, set_m_IntValue: i32 = 0x4;
            safe fn m_UIntValue, set_m_UIntValue: u32 = 0x4;
            safe fn m_LongValue, set_m_LongValue: i64 = 0x8;
            safe fn m_ULongValue, set_m_ULongValue: u64 = 0x8;
            safe fn m_FloatValue, set_m_FloatValue: f32 = 0x4;
            safe fn m_DoubleValue, set_m_DoubleValue: f64 = 0x8;
        }
        methods {
            inst fn ConvertTo(_cordl_type: crate::System::TypeCode) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_PrimitiveValue0(other: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue) -> bool = "Equals";
            static fn From<TValue>(value: TValue) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue;
            static fn FromBoolean(value: bool) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue;
            static fn FromByte(value: u8) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue;
            static fn FromChar(value: __il::Il2CppChar) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue;
            static fn FromDouble(value: f64) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue;
            static fn FromInt16(value: i16) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue;
            static fn FromInt32(value: i32) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue;
            static fn FromInt64(value: i64) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue;
            static fn FromObject(value: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue;
            static fn FromSByte(value: i8) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue;
            static fn FromSingle(value: f32) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue;
            static fn FromString(value: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue;
            static fn FromUInt16(value: u16) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue;
            static fn FromUInt32(value: u32) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue;
            static fn FromUInt64(value: u64) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetTypeCode() -> crate::System::TypeCode;
            inst fn ToBoolean(provider: __il::Gc<crate::System::IFormatProvider>) -> bool;
            inst fn ToByte(provider: __il::Gc<crate::System::IFormatProvider>) -> u8;
            inst fn ToChar(provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Il2CppChar;
            inst fn ToDateTime(provider: __il::Gc<crate::System::IFormatProvider>) -> crate::System::DateTime;
            inst fn ToDecimal(provider: __il::Gc<crate::System::IFormatProvider>) -> crate::System::Decimal;
            inst fn ToDouble(provider: __il::Gc<crate::System::IFormatProvider>) -> f64;
            inst fn ToInt16(provider: __il::Gc<crate::System::IFormatProvider>) -> i16;
            inst fn ToInt32(provider: __il::Gc<crate::System::IFormatProvider>) -> i32;
            inst fn ToInt64(provider: __il::Gc<crate::System::IFormatProvider>) -> i64;
            inst fn ToObject() -> __il::Gc<__il::Il2CppObject>;
            inst fn ToSByte(provider: __il::Gc<crate::System::IFormatProvider>) -> i8;
            inst fn ToSingle(provider: __il::Gc<crate::System::IFormatProvider>) -> f32;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_IFormatProvider1(provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToType(conversionType: __il::Gc<crate::System::Type>, provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ToUInt16(provider: __il::Gc<crate::System::IFormatProvider>) -> u16;
            inst fn ToUInt32(provider: __il::Gc<crate::System::IFormatProvider>) -> u32;
            inst fn ToUInt64(provider: __il::Gc<crate::System::IFormatProvider>) -> u64;
            inst fn _ctor_Il2CppChar1(value: __il::Il2CppChar) = ".ctor";
            inst fn _ctor__cordl_bool0(value: bool) = ".ctor";
            inst fn _ctor_f32_10(value: f32) = ".ctor";
            inst fn _ctor_f64_11(value: f64) = ".ctor";
            inst fn _ctor_i16_4(value: i16) = ".ctor";
            inst fn _ctor_i32_6(value: i32) = ".ctor";
            inst fn _ctor_i64_8(value: i64) = ".ctor";
            inst fn _ctor_i8_3(value: i8) = ".ctor";
            inst fn _ctor_u16_5(value: u16) = ".ctor";
            inst fn _ctor_u32_7(value: u32) = ".ctor";
            inst fn _ctor_u64_9(value: u64) = ".ctor";
            inst fn _ctor_u8_2(value: u8) = ".ctor";
            inst fn get_isEmpty() -> bool;
            inst fn get_type() -> crate::System::TypeCode;
            inst fn get_valuePtr() -> __il::Gc<__il::Il2CppObject>;
            static fn op_Equality(left: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue, right: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue) -> bool;
            static fn op_Implicit_Il2CppChar1(value: __il::Il2CppChar) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue = "op_Implicit";
            static fn op_Implicit__cordl_bool0(value: bool) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue = "op_Implicit";
            static fn op_Implicit_f32_10(value: f32) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue = "op_Implicit";
            static fn op_Implicit_f64_11(value: f64) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue = "op_Implicit";
            static fn op_Implicit_i16_4(value: i16) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue = "op_Implicit";
            static fn op_Implicit_i32_6(value: i32) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue = "op_Implicit";
            static fn op_Implicit_i64_8(value: i64) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue = "op_Implicit";
            static fn op_Implicit_i8_3(value: i8) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue = "op_Implicit";
            static fn op_Implicit_u16_5(value: u16) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue = "op_Implicit";
            static fn op_Implicit_u32_7(value: u32) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue = "op_Implicit";
            static fn op_Implicit_u64_9(value: u64) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue = "op_Implicit";
            static fn op_Implicit_u8_2(value: u8) -> crate::UnityEngine::InputSystem::Utilities::PrimitiveValue = "op_Implicit";
            static fn op_Inequality(left: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue, right: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue) -> bool;
        }
    }
}
