use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaNumericFacet")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaNumericFacet", feature = "System+Xml+Schema+XmlSchemaNumericFacet")]
    class XmlSchemaNumericFacet: crate::System::Xml::Schema::XmlSchemaFacet, contract = XmlSchemaNumericFacet_Methods {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
