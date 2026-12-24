use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+IDtdAttributeInfo")]
cordl_type! {
    #[il2cpp("System.Xml", "IDtdAttributeInfo", feature = "System+Xml+IDtdAttributeInfo")]
    interface IDtdAttributeInfo, contract = IDtdAttributeInfo_Methods {
        methods {
            virtual(5) fn get_IsDeclaredInExternal() -> bool;
            virtual(4) fn get_IsNonCDataType() -> bool;
            virtual(6) fn get_IsXmlAttribute() -> bool;
            virtual(2) fn get_LineNumber() -> i32;
            virtual(3) fn get_LinePosition() -> i32;
            virtual(1) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(0) fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
