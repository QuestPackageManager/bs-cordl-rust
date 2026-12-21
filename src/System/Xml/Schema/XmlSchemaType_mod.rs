use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaType")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaType", feature = "System+Xml+Schema+XmlSchemaType")]
    class XmlSchemaType: crate::System::Xml::Schema::XmlSchemaAnnotated {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub _cordl_final: crate::System::Xml::Schema::XmlSchemaDerivationMethod,
            pub derivedBy: crate::System::Xml::Schema::XmlSchemaDerivationMethod,
            pub baseSchemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>,
            pub datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>,
            pub finalResolved: crate::System::Xml::Schema::XmlSchemaDerivationMethod,
            pub elementDecl: __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>,
            pub qname: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub redefined: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>,
            pub contentType: crate::System::Xml::Schema::XmlSchemaContentType,
        }
        methods {
            static fn GetBuiltInComplexType(qualifiedName: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaComplexType>;
            static fn GetBuiltInSimpleType_XmlQualifiedName0(qualifiedName: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType> = "GetBuiltInSimpleType";
            static fn GetBuiltInSimpleType_XmlTypeCode1(typeCode: crate::System::Xml::Schema::XmlTypeCode) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType> = "GetBuiltInSimpleType";
            static fn IsDerivedFrom(derivedType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>, baseType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>, except: crate::System::Xml::Schema::XmlSchemaDerivationMethod) -> bool;
            static fn IsDerivedFromDatatype(derivedDataType: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>, baseDataType: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>, except: crate::System::Xml::Schema::XmlSchemaDerivationMethod) -> bool;
            ctor fn New();
            inst fn SetBaseSchemaType(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>);
            inst fn SetContentType(value: crate::System::Xml::Schema::XmlSchemaContentType);
            inst fn SetDatatype(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>);
            inst fn SetDerivedBy(value: crate::System::Xml::Schema::XmlSchemaDerivationMethod);
            inst fn SetFinalResolved(value: crate::System::Xml::Schema::XmlSchemaDerivationMethod);
            inst fn SetQualifiedName(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn _ctor() = ".ctor";
            inst fn get_BaseXmlSchemaType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaType>;
            inst fn get_Datatype() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>;
            inst fn get_DerivedBy() -> crate::System::Xml::Schema::XmlSchemaDerivationMethod;
            inst fn get_ElementDecl() -> __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>;
            inst fn get_Final() -> crate::System::Xml::Schema::XmlSchemaDerivationMethod;
            inst fn get_FinalResolved() -> crate::System::Xml::Schema::XmlSchemaDerivationMethod;
            virtual(14) fn get_IsMixed() -> bool;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(11) fn get_NameAttribute() -> __il::Gc<__il::Il2CppString>;
            inst fn get_QualifiedName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn get_Redefined() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaType>;
            inst fn get_SchemaContentType() -> crate::System::Xml::Schema::XmlSchemaContentType;
            inst fn get_TypeCode() -> crate::System::Xml::Schema::XmlTypeCode;
            inst fn get_ValueConverter() -> __il::Gc<crate::System::Xml::Schema::XmlValueConverter>;
            inst fn set_ElementDecl(value: __il::Gc<crate::System::Xml::Schema::SchemaElementDecl>);
            inst fn set_Final(value: crate::System::Xml::Schema::XmlSchemaDerivationMethod);
            virtual(15) fn set_IsMixed(value: bool);
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            virtual(12) fn set_NameAttribute(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Redefined(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>);
        }
    }
}
