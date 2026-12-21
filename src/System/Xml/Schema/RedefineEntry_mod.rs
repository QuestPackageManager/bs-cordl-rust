use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+RedefineEntry")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "RedefineEntry", feature = "System+Xml+Schema+RedefineEntry")]
    class RedefineEntry: __il::Il2CppObject {
        fields {
            pub redefine: __il::Gc<crate::System::Xml::Schema::XmlSchemaRedefine>,
            pub schemaToUpdate: __il::Gc<crate::System::Xml::Schema::XmlSchema>,
        }
        methods {
            ctor fn New(external: __il::Gc<crate::System::Xml::Schema::XmlSchemaRedefine>, schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>);
            inst fn _ctor(external: __il::Gc<crate::System::Xml::Schema::XmlSchemaRedefine>, schema: __il::Gc<crate::System::Xml::Schema::XmlSchema>) = ".ctor";
        }
    }
}
