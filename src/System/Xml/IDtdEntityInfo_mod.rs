use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+IDtdEntityInfo")]
cordl_type! {
    #[il2cpp("System.Xml", "IDtdEntityInfo", feature = "System+Xml+IDtdEntityInfo")]
    interface IDtdEntityInfo, contract = IDtdEntityInfo_Methods {
        methods {
            virtual(5) fn get_BaseUriString() -> __il::Gc<__il::Il2CppString>;
            virtual(6) fn get_DeclaredUriString() -> __il::Gc<__il::Il2CppString>;
            virtual(2) fn get_IsDeclaredInExternal() -> bool;
            virtual(1) fn get_IsExternal() -> bool;
            virtual(4) fn get_IsParameterEntity() -> bool;
            virtual(3) fn get_IsUnparsedEntity() -> bool;
            virtual(10) fn get_LineNumber() -> i32;
            virtual(11) fn get_LinePosition() -> i32;
            virtual(0) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_PublicId() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_SystemId() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn get_Text() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
