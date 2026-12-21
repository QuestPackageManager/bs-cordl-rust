use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+SimpleType")]
cordl_type! {
    #[il2cpp("System.Data", "SimpleType", feature = "System+Data+SimpleType")]
    class SimpleType: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _baseType: __il::Gc<__il::Il2CppString>,
            pub _baseSimpleType: __il::Gc<crate::System::Data::SimpleType>,
            pub _xmlBaseType: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub _name: __il::Gc<__il::Il2CppString>,
            pub _length: i32,
            pub _minLength: i32,
            pub _maxLength: i32,
            pub _pattern: __il::Gc<__il::Il2CppString>,
            pub _ns: __il::Gc<__il::Il2CppString>,
            pub _maxExclusive: __il::Gc<__il::Il2CppString>,
            pub _maxInclusive: __il::Gc<__il::Il2CppString>,
            pub _minExclusive: __il::Gc<__il::Il2CppString>,
            pub _minInclusive: __il::Gc<__il::Il2CppString>,
            pub _enumeration: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn CanHaveMaxLength() -> bool;
            inst fn ConvertToAnnonymousSimpleType();
            static fn CreateByteArrayType(encoding: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Data::SimpleType>;
            static fn CreateEnumeratedType(values: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Data::SimpleType>;
            static fn CreateLimitedStringType(length: i32) -> __il::Gc<crate::System::Data::SimpleType>;
            static fn CreateSimpleType(typeCode: crate::System::Data::Common::StorageType, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Data::SimpleType>;
            inst fn HasConflictingDefinition(otherSimpleType: __il::Gc<crate::System::Data::SimpleType>) -> __il::Gc<__il::Il2CppString>;
            inst fn IsPlainString() -> bool;
            inst fn LoadTypeValues(node: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>);
            ctor fn New_Il2CppString0(baseType: __il::Gc<__il::Il2CppString>);
            ctor fn New_XmlSchemaSimpleType1(node: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>);
            inst fn QualifiedName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn ToNode(dc: __il::Gc<crate::System::Xml::XmlDocument>, prefixes: __il::Gc<crate::System::Collections::Hashtable>, inRemoting: bool) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn _ctor_Il2CppString0(baseType: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_XmlSchemaSimpleType1(node: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>) = ".ctor";
            inst fn get_BaseSimpleType() -> __il::Gc<crate::System::Data::SimpleType>;
            inst fn get_BaseType() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Length() -> i32;
            inst fn get_MaxLength() -> i32;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SimpleTypeQualifiedName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_XmlBaseType() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn set_MaxLength(value: i32);
        }
    }
}
