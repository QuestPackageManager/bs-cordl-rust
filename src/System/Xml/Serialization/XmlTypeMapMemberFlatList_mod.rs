use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlTypeMapMemberFlatList")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlTypeMapMemberFlatList", feature = "System+Xml+Serialization+XmlTypeMapMemberFlatList")]
    class XmlTypeMapMemberFlatList: crate::System::Xml::Serialization::XmlTypeMapMemberExpandable {
        fields {
            pub _listMap: __il::Gc<crate::System::Xml::Serialization::ListMap>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_ListMap() -> __il::Gc<crate::System::Xml::Serialization::ListMap>;
            inst fn set_ListMap(value: __il::Gc<crate::System::Xml::Serialization::ListMap>);
        }
    }
}
