use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+XMLSchema")]
cordl_type! {
    #[il2cpp("System.Data", "XMLSchema", feature = "System+Data+XMLSchema")]
    class XMLSchema: __il::Il2CppObject {
        methods {
            static fn FEqualIdentity(node: __il::Gc<crate::System::Xml::XmlNode>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> bool;
            static fn GenUniqueColumnName(proposedName: __il::Gc<__il::Il2CppString>, table: __il::Gc<crate::System::Data::DataTable>) -> __il::Gc<__il::Il2CppString>;
            static fn GetBooleanAttribute(element: __il::Gc<crate::System::Xml::XmlElement>, attrName: __il::Gc<__il::Il2CppString>, attrNS: __il::Gc<__il::Il2CppString>, defVal: bool) -> bool;
            static fn GetConverter(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::ComponentModel::TypeConverter>;
            ctor fn New();
            static fn SetProperties(instance: __il::Gc<__il::Il2CppObject>, attrs: __il::Gc<crate::System::Xml::XmlAttributeCollection>);
            inst fn _ctor() = ".ctor";
        }
    }
}
