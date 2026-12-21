use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+TypeTranslator")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "TypeTranslator", feature = "System+Xml+Serialization+TypeTranslator")]
    class TypeTranslator: __il::Il2CppObject {
        methods {
            static fn FindPrimitiveTypeData(typeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Serialization::TypeData>;
            static fn GetArrayName(elemName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetPrimitiveTypeData_Il2CppString0(typeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Serialization::TypeData> = "GetPrimitiveTypeData";
            static fn GetPrimitiveTypeData__cordl_bool1(typeName: __il::Gc<__il::Il2CppString>, nullable: bool) -> __il::Gc<crate::System::Xml::Serialization::TypeData> = "GetPrimitiveTypeData";
            static fn GetTypeData_Il2CppString__cordl_bool1(runtimeType: __il::Gc<crate::System::Type>, xmlDataType: __il::Gc<__il::Il2CppString>, underlyingEnumType: bool) -> __il::Gc<crate::System::Xml::Serialization::TypeData> = "GetTypeData";
            static fn GetTypeData_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Xml::Serialization::TypeData> = "GetTypeData";
            static fn ParseArrayType(arrayType: __il::Gc<__il::Il2CppString>, _cordl_type: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, ns: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, dimensions: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
        }
    }
}
