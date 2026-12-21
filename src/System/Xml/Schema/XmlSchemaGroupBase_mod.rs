use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaGroupBase")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaGroupBase", feature = "System+Xml+Schema+XmlSchemaGroupBase")]
    class XmlSchemaGroupBase: crate::System::Xml::Schema::XmlSchemaParticle {
        methods {
            ctor fn New();
            virtual(17) fn SetItems(newItems: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>);
            inst fn _ctor() = ".ctor";
            virtual(16) fn get_Items() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>;
        }
    }
}
