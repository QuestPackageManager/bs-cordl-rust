use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlTypeMapMemberAnyElement")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlTypeMapMemberAnyElement", feature = "System+Xml+Serialization+XmlTypeMapMemberAnyElement")]
    class XmlTypeMapMemberAnyElement: crate::System::Xml::Serialization::XmlTypeMapMemberExpandable {
        methods {
            inst fn IsElementDefined(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_IsDefaultAny() -> bool;
        }
    }
}
