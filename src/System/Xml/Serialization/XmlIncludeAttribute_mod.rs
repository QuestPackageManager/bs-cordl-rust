use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlIncludeAttribute")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlIncludeAttribute", feature = "System+Xml+Serialization+XmlIncludeAttribute")]
    class XmlIncludeAttribute: crate::System::Attribute {
        fields {
            pub _cordl_type: __il::Gc<crate::System::Type>,
        }
        methods {
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
