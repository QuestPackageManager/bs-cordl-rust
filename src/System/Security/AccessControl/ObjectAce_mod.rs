use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+ObjectAce")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "ObjectAce", feature = "System+Security+AccessControl+ObjectAce")]
    class ObjectAce: crate::System::Security::AccessControl::QualifiedAce {
        fields {
            pub object_ace_type: crate::System::Guid,
            pub inherited_object_type: crate::System::Guid,
            pub object_ace_flags: crate::System::Security::AccessControl::ObjectAceFlags,
        }
        methods {
            static fn ConvertType(qualifier: crate::System::Security::AccessControl::AceQualifier, isCallback: bool) -> crate::System::Security::AccessControl::AceType;
            virtual(5) fn GetBinaryForm(binaryForm: __il::Gc<__il::Il2CppArray<u8>>, offset: i32);
            ctor fn New_AceFlags_AceQualifier_i32_SecurityIdentifier_ObjectAceFlags_Guid_Guid__cordl_bool_Il2CppArray0(aceFlags: crate::System::Security::AccessControl::AceFlags, qualifier: crate::System::Security::AccessControl::AceQualifier, accessMask: i32, sid: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>, flags: crate::System::Security::AccessControl::ObjectAceFlags, _cordl_type: crate::System::Guid, inheritedType: crate::System::Guid, isCallback: bool, opaque: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppArray_i32_1(binaryForm: __il::Gc<__il::Il2CppArray<u8>>, offset: i32);
            inst fn ReadGuid(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> crate::System::Guid;
            inst fn WriteGuid(val: crate::System::Guid, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32);
            inst fn _ctor_AceFlags_AceQualifier_i32_SecurityIdentifier_ObjectAceFlags_Guid_Guid__cordl_bool_Il2CppArray0(aceFlags: crate::System::Security::AccessControl::AceFlags, qualifier: crate::System::Security::AccessControl::AceQualifier, accessMask: i32, sid: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>, flags: crate::System::Security::AccessControl::ObjectAceFlags, _cordl_type: crate::System::Guid, inheritedType: crate::System::Guid, isCallback: bool, opaque: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_1(binaryForm: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) = ".ctor";
            virtual(4) fn get_BinaryLength() -> i32;
            inst fn get_InheritedObjectAceType() -> crate::System::Guid;
            inst fn get_InheritedObjectAceTypePresent() -> bool;
            inst fn get_ObjectAceFlags() -> crate::System::Security::AccessControl::ObjectAceFlags;
            inst fn get_ObjectAceType() -> crate::System::Guid;
            inst fn get_ObjectAceTypePresent() -> bool;
            inst fn set_InheritedObjectAceType(value: crate::System::Guid);
            inst fn set_ObjectAceFlags(value: crate::System::Security::AccessControl::ObjectAceFlags);
            inst fn set_ObjectAceType(value: crate::System::Guid);
        }
    }
}
