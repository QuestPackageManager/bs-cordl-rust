use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlComplianceUtil")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlComplianceUtil", feature = "System+Xml+XmlComplianceUtil")]
    class XmlComplianceUtil: __il::Il2CppObject {
        methods {
            static fn CDataNormalize(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn NonCDataNormalize(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
