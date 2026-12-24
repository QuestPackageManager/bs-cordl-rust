use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+IDtdAttributeListInfo")]
cordl_type! {
    #[il2cpp("System.Xml", "IDtdAttributeListInfo", feature = "System+Xml+IDtdAttributeListInfo")]
    interface IDtdAttributeListInfo, contract = IDtdAttributeListInfo_Methods {
        methods {
            virtual(1) fn LookupAttribute(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::IDtdAttributeInfo>;
            virtual(2) fn LookupDefaultAttributes() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Xml::IDtdDefaultAttributeInfo>>>;
            virtual(0) fn get_HasNonCDataAttributes() -> bool;
        }
    }
}
