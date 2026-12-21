use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+ValidationEventArgs")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "ValidationEventArgs", feature = "System+Xml+Schema+ValidationEventArgs")]
    class ValidationEventArgs: crate::System::EventArgs {
        fields {
            pub ex: __il::Gc<crate::System::Xml::Schema::XmlSchemaException>,
            pub severity: crate::System::Xml::Schema::XmlSeverityType,
        }
        methods {
            ctor fn New_XmlSchemaException0(ex: __il::Gc<crate::System::Xml::Schema::XmlSchemaException>);
            ctor fn New_XmlSeverityType1(ex: __il::Gc<crate::System::Xml::Schema::XmlSchemaException>, severity: crate::System::Xml::Schema::XmlSeverityType);
            inst fn _ctor_XmlSchemaException0(ex: __il::Gc<crate::System::Xml::Schema::XmlSchemaException>) = ".ctor";
            inst fn _ctor_XmlSeverityType1(ex: __il::Gc<crate::System::Xml::Schema::XmlSchemaException>, severity: crate::System::Xml::Schema::XmlSeverityType) = ".ctor";
            inst fn get_Exception() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaException>;
            inst fn get_Severity() -> crate::System::Xml::Schema::XmlSeverityType;
        }
    }
}
