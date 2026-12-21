use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaAll")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaAll", feature = "System+Xml+Schema+XmlSchemaAll")]
    class XmlSchemaAll: crate::System::Xml::Schema::XmlSchemaGroupBase {
        fields {
            pub items: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>,
        }
        methods {
            ctor fn New();
            virtual(17) fn SetItems(newItems: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>);
            inst fn _ctor() = ".ctor";
            virtual(14) fn get_IsEmpty() -> bool;
            virtual(16) fn get_Items() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>;
        }
    }
}
