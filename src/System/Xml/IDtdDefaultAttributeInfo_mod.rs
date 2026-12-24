use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+IDtdDefaultAttributeInfo")]
cordl_type! {
    #[il2cpp("System.Xml", "IDtdDefaultAttributeInfo", feature = "System+Xml+IDtdDefaultAttributeInfo")]
    interface IDtdDefaultAttributeInfo, contract = IDtdDefaultAttributeInfo_Methods {
        implements {
            crate::System::Xml::IDtdAttributeInfo,
        }
        methods {
            virtual(0) fn get_DefaultValueExpanded() -> __il::Gc<__il::Il2CppString>;
            virtual(1) fn get_DefaultValueTyped() -> __il::Gc<__il::Il2CppObject>;
            virtual(2) fn get_ValueLineNumber() -> i32;
            virtual(3) fn get_ValueLinePosition() -> i32;
        }
    }
}
