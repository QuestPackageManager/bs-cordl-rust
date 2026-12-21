use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaInclude")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaInclude", feature = "System+Xml+Schema+XmlSchemaInclude")]
    class XmlSchemaInclude: crate::System::Xml::Schema::XmlSchemaExternal {
        fields {
            pub annotation: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnnotation>,
        }
        methods {
            virtual(10) fn AddAnnotation(annotation: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnnotation>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
