use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+IDtdInfo")]
cordl_type! {
    #[il2cpp("System.Xml", "IDtdInfo", feature = "System+Xml+IDtdInfo")]
    interface IDtdInfo, contract = IDtdInfo_Methods {
        methods {
            virtual(4) fn LookupAttributeList(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::IDtdAttributeListInfo>;
            virtual(5) fn LookupEntity(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::IDtdEntityInfo>;
            virtual(2) fn get_HasDefaultAttributes() -> bool;
            virtual(3) fn get_HasNonCDataAttributes() -> bool;
            virtual(1) fn get_InternalDtdSubset() -> __il::Gc<__il::Il2CppString>;
            virtual(0) fn get_Name() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
        }
    }
}
