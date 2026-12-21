use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaKeyref")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaKeyref", feature = "System+Xml+Schema+XmlSchemaKeyref")]
    class XmlSchemaKeyref: crate::System::Xml::Schema::XmlSchemaIdentityConstraint {
        fields {
            pub refer: __il::Gc<crate::System::Xml::XmlQualifiedName>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Refer() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn set_Refer(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
        }
    }
}
