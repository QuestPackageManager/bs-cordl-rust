use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+Converter")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "Converter", feature = "System+Runtime+Serialization+Formatters+Binary+Converter")]
    class Converter: __il::Il2CppObject {
        methods {
            static fn CreatePrimitiveArray(code: crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE, length: i32) -> __il::Gc<crate::System::Array>;
            static fn FromString(value: __il::Gc<__il::Il2CppString>, code: crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE) -> __il::Gc<__il::Il2CppObject>;
            static fn InitArrayTypeA();
            static fn InitCodeA();
            static fn InitTypeA();
            static fn InitTypeCodeA();
            static fn InitValueA();
            static fn IsPrimitiveArray(_cordl_type: __il::Gc<crate::System::Type>, typeInformation: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            static fn IsWriteAsByteArray(code: crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE) -> bool;
            static fn ToArrayType(code: crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE) -> __il::Gc<crate::System::Type>;
            static fn ToCode(_cordl_type: __il::Gc<crate::System::Type>) -> crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE;
            static fn ToComType(code: crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE) -> __il::Gc<__il::Il2CppString>;
            static fn ToPrimitiveTypeEnum(typeCode: crate::System::TypeCode) -> crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE;
            static fn ToType(code: crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE) -> __il::Gc<crate::System::Type>;
            static fn ToTypeCode(code: crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE) -> crate::System::TypeCode;
            static fn TypeLength(code: crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE) -> i32;
        }
    }
}
