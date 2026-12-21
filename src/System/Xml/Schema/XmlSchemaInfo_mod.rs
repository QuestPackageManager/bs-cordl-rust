use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaInfo")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaInfo", feature = "System+Xml+Schema+XmlSchemaInfo")]
    class XmlSchemaInfo: __il::Il2CppObject {
        implements {
            crate::System::Xml::Schema::IXmlSchemaInfo,
        }
        fields {
            pub isDefault: bool,
            pub isNil: bool,
            pub schemaElement: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>,
            pub schemaAttribute: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttribute>,
            pub schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>,
            pub memberType: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>,
            pub validity: crate::System::Xml::Schema::XmlSchemaValidity,
            pub contentType: crate::System::Xml::Schema::XmlSchemaContentType,
        }
        methods {
            inst fn Clear();
            ctor fn New_0();
            ctor fn New_XmlSchemaValidity1(validity: crate::System::Xml::Schema::XmlSchemaValidity);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_XmlSchemaValidity1(validity: crate::System::Xml::Schema::XmlSchemaValidity) = ".ctor";
            inst fn get_ContentType() -> crate::System::Xml::Schema::XmlSchemaContentType;
            inst fn get_HasDefaultValue() -> bool;
            inst fn get_IsDefault() -> bool;
            inst fn get_IsNil() -> bool;
            inst fn get_IsUnionType() -> bool;
            inst fn get_MemberType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>;
            inst fn get_SchemaAttribute() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAttribute>;
            inst fn get_SchemaElement() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>;
            inst fn get_SchemaType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaType>;
            inst fn get_Validity() -> crate::System::Xml::Schema::XmlSchemaValidity;
            inst fn get_XmlType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaType>;
            inst fn set_IsDefault(value: bool);
            inst fn set_IsNil(value: bool);
            inst fn set_MemberType(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>);
            inst fn set_SchemaAttribute(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaAttribute>);
            inst fn set_SchemaElement(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>);
            inst fn set_SchemaType(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>);
            inst fn set_Validity(value: crate::System::Xml::Schema::XmlSchemaValidity);
        }
    }
}
