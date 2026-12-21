use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+CommonAce")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "CommonAce", feature = "System+Security+AccessControl+CommonAce")]
    class CommonAce: crate::System::Security::AccessControl::QualifiedAce {
        methods {
            static fn ConvertType(qualifier: crate::System::Security::AccessControl::AceQualifier, isCallback: bool) -> crate::System::Security::AccessControl::AceType;
            virtual(5) fn GetBinaryForm(binaryForm: __il::Gc<__il::Il2CppArray<u8>>, offset: i32);
            ctor fn New_AceFlags_AceQualifier_i32_SecurityIdentifier__cordl_bool_Il2CppArray0(flags: crate::System::Security::AccessControl::AceFlags, qualifier: crate::System::Security::AccessControl::AceQualifier, accessMask: i32, sid: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>, isCallback: bool, opaque: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppArray_i32_1(binaryForm: __il::Gc<__il::Il2CppArray<u8>>, offset: i32);
            inst fn _ctor_AceFlags_AceQualifier_i32_SecurityIdentifier__cordl_bool_Il2CppArray0(flags: crate::System::Security::AccessControl::AceFlags, qualifier: crate::System::Security::AccessControl::AceQualifier, accessMask: i32, sid: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>, isCallback: bool, opaque: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_1(binaryForm: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) = ".ctor";
            virtual(4) fn get_BinaryLength() -> i32;
        }
    }
}
