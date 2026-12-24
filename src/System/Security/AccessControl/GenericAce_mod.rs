use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+GenericAce")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "GenericAce", feature = "System+Security+AccessControl+GenericAce")]
    class GenericAce: __il::Il2CppObject, contract = GenericAce_Methods {
        fields {
            pub ace_flags: crate::System::Security::AccessControl::AceFlags,
            pub ace_type: crate::System::Security::AccessControl::AceType,
        }
        methods {
            static fn CreateFromBinaryForm(binaryForm: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> __il::Gc<crate::System::Security::AccessControl::GenericAce>;
            inst fn Equals(o: __il::Gc<__il::Il2CppObject>) -> bool;
            abstract(5) fn GetBinaryForm(binaryForm: __il::Gc<__il::Il2CppArray<u8>>, offset: i32);
            inst fn GetHashCode() -> i32;
            static fn IsObjectType(_cordl_type: crate::System::Security::AccessControl::AceType) -> bool;
            ctor fn New_AceType_AceFlags0(_cordl_type: crate::System::Security::AccessControl::AceType, flags: crate::System::Security::AccessControl::AceFlags);
            ctor fn New_Il2CppArray_i32_1(binaryForm: __il::Gc<__il::Il2CppArray<u8>>, offset: i32);
            static fn ReadInt(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32;
            static fn ReadUShort(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> u16;
            static fn WriteInt(val: i32, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32);
            static fn WriteUShort(val: u16, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32);
            inst fn _ctor_AceType_AceFlags0(_cordl_type: crate::System::Security::AccessControl::AceType, flags: crate::System::Security::AccessControl::AceFlags) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_1(binaryForm: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) = ".ctor";
            inst fn get_AceFlags() -> crate::System::Security::AccessControl::AceFlags;
            inst fn get_AceType() -> crate::System::Security::AccessControl::AceType;
            inst fn get_AuditFlags() -> crate::System::Security::AccessControl::AuditFlags;
            abstract(4) fn get_BinaryLength() -> i32;
            inst fn get_InheritanceFlags() -> crate::System::Security::AccessControl::InheritanceFlags;
            inst fn get_IsInherited() -> bool;
            inst fn get_PropagationFlags() -> crate::System::Security::AccessControl::PropagationFlags;
            static fn op_Equality(left: __il::Gc<crate::System::Security::AccessControl::GenericAce>, right: __il::Gc<crate::System::Security::AccessControl::GenericAce>) -> bool;
            static fn op_Inequality(left: __il::Gc<crate::System::Security::AccessControl::GenericAce>, right: __il::Gc<crate::System::Security::AccessControl::GenericAce>) -> bool;
        }
    }
}
