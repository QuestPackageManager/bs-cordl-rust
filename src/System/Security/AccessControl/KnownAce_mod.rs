use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+KnownAce")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "KnownAce", feature = "System+Security+AccessControl+KnownAce")]
    class KnownAce: crate::System::Security::AccessControl::GenericAce, fields_at = 0x14, contract = KnownAce_Methods {
        fields {
            pub access_mask: i32,
            pub identifier: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>,
        }
        methods {
            ctor fn New_AceType_AceFlags0(_cordl_type: crate::System::Security::AccessControl::AceType, flags: crate::System::Security::AccessControl::AceFlags);
            ctor fn New_Il2CppArray_i32_1(binaryForm: __il::Gc<__il::Il2CppArray<u8>>, offset: i32);
            inst fn _ctor_AceType_AceFlags0(_cordl_type: crate::System::Security::AccessControl::AceType, flags: crate::System::Security::AccessControl::AceFlags) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_1(binaryForm: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) = ".ctor";
            inst fn get_AccessMask() -> i32;
            inst fn get_SecurityIdentifier() -> __il::Gc<crate::System::Security::Principal::SecurityIdentifier>;
            inst fn set_AccessMask(value: i32);
            inst fn set_SecurityIdentifier(value: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>);
        }
    }
}
