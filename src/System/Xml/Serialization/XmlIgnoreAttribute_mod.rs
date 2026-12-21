use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlIgnoreAttribute")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlIgnoreAttribute", feature = "System+Xml+Serialization+XmlIgnoreAttribute")]
    class XmlIgnoreAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
