use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlTypeMapMemberExpandable")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlTypeMapMemberExpandable", feature = "System+Xml+Serialization+XmlTypeMapMemberExpandable")]
    class XmlTypeMapMemberExpandable: crate::System::Xml::Serialization::XmlTypeMapMemberElement {
        fields {
            pub _flatArrayIndex: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_FlatArrayIndex() -> i32;
            inst fn set_FlatArrayIndex(value: i32);
        }
    }
}
