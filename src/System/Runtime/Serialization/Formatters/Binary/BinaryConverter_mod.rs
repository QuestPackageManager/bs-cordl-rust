use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+BinaryConverter")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "BinaryConverter", feature = "System+Runtime+Serialization+Formatters+Binary+BinaryConverter")]
    class BinaryConverter: __il::Il2CppObject {
        methods {
            static fn GetBinaryTypeInfo(_cordl_type: __il::Gc<crate::System::Type>, objectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>, typeName: __il::Gc<__il::Il2CppString>, objectWriter: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ObjectWriter>, typeInformation: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, assemId: __il::ByRefMut<i32>) -> crate::System::Runtime::Serialization::Formatters::Binary::BinaryTypeEnum;
            static fn GetParserBinaryTypeInfo(_cordl_type: __il::Gc<crate::System::Type>, typeInformation: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> crate::System::Runtime::Serialization::Formatters::Binary::BinaryTypeEnum;
            static fn ReadTypeInfo(binaryTypeEnum: crate::System::Runtime::Serialization::Formatters::Binary::BinaryTypeEnum, input: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryParser>, assemId: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppObject>;
            static fn TypeFromInfo(binaryTypeEnum: crate::System::Runtime::Serialization::Formatters::Binary::BinaryTypeEnum, typeInformation: __il::Gc<__il::Il2CppObject>, objectReader: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ObjectReader>, assemblyInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryAssemblyInfo>, primitiveTypeEnum: __il::ByRefMut<crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE>, typeString: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, _cordl_type: __il::ByRefMut<__il::Gc<crate::System::Type>>, isVariant: __il::ByRefMut<bool>);
            static fn WriteTypeInfo(binaryTypeEnum: crate::System::Runtime::Serialization::Formatters::Binary::BinaryTypeEnum, typeInformation: __il::Gc<__il::Il2CppObject>, assemId: i32, sout: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryWriter>);
        }
    }
}
