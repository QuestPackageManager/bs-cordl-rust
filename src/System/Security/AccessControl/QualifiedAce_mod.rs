use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+QualifiedAce")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "QualifiedAce", feature = "System+Security+AccessControl+QualifiedAce")]
    class QualifiedAce: crate::System::Security::AccessControl::KnownAce, contract = QualifiedAce_Methods {
        fields {
            pub opaque: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn GetOpaque() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_AceType_AceFlags_Il2CppArray0(_cordl_type: crate::System::Security::AccessControl::AceType, flags: crate::System::Security::AccessControl::AceFlags, opaque: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppArray_i32_1(binaryForm: __il::Gc<__il::Il2CppArray<u8>>, offset: i32);
            inst fn SetOpaque(opaque: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor_AceType_AceFlags_Il2CppArray0(_cordl_type: crate::System::Security::AccessControl::AceType, flags: crate::System::Security::AccessControl::AceFlags, opaque: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_1(binaryForm: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) = ".ctor";
            inst fn get_AceQualifier() -> crate::System::Security::AccessControl::AceQualifier;
            inst fn get_IsCallback() -> bool;
            inst fn get_OpaqueLength() -> i32;
        }
    }
}
