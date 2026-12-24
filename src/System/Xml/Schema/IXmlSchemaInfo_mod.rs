use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+IXmlSchemaInfo")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "IXmlSchemaInfo", feature = "System+Xml+Schema+IXmlSchemaInfo")]
    interface IXmlSchemaInfo, contract = IXmlSchemaInfo_Methods {
        methods {
            virtual(1) fn get_IsDefault() -> bool;
            virtual(2) fn get_IsNil() -> bool;
            virtual(3) fn get_MemberType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>;
            virtual(6) fn get_SchemaAttribute() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAttribute>;
            virtual(5) fn get_SchemaElement() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaElement>;
            virtual(4) fn get_SchemaType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaType>;
            virtual(0) fn get_Validity() -> crate::System::Xml::Schema::XmlSchemaValidity;
        }
    }
}
