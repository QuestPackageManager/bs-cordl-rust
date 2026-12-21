use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaParticle+EmptyParticle")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaParticle/EmptyParticle", feature = "System+Xml+Schema+XmlSchemaParticle+EmptyParticle")]
    class XmlSchemaParticle_EmptyParticle: crate::System::Xml::Schema::XmlSchemaParticle {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(14) fn get_IsEmpty() -> bool;
        }
    }
}
