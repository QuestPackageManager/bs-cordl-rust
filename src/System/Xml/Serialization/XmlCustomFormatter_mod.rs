use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlCustomFormatter")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlCustomFormatter", feature = "System+Xml+Serialization+XmlCustomFormatter")]
    class XmlCustomFormatter: __il::Il2CppObject {
        methods {
            static fn FromEnum(value: i64, values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, ids: __il::Gc<__il::Il2CppArray<i64>>, typeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn FromXmlNCName(ncName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn FromXmlName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn FromXmlString(_cordl_type: __il::Gc<crate::System::Xml::Serialization::TypeData>, value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            static fn ToXmlString(_cordl_type: __il::Gc<crate::System::Xml::Serialization::TypeData>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
