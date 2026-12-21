use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Principal+SecurityIdentifier")]
cordl_type! {
    #[il2cpp("System.Security.Principal", "SecurityIdentifier", feature = "System+Security+Principal+SecurityIdentifier")]
    class SecurityIdentifier: crate::System::Security::Principal::IdentityReference {
        implements {
            crate::System::IComparable_1<__il::Gc<crate::System::Security::Principal::SecurityIdentifier>>,
        }
        fields {
            pub buffer: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn CompareTo(sid: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>) -> i32;
            inst fn CreateFromBinaryForm(binaryForm: crate::System::IntPtr, length: i32);
            virtual(0) fn Equals_Il2CppObject0(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_SecurityIdentifier1(sid: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>) -> bool = "Equals";
            inst fn GetBinaryForm(binaryForm: __il::Gc<__il::Il2CppArray<u8>>, offset: i32);
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetSidAuthority() -> u64;
            inst fn GetSidSubAuthority(index: u8) -> u32;
            inst fn GetSidSubAuthorityCount() -> u8;
            ctor fn New_Il2CppArray_i32_1(binaryForm: __il::Gc<__il::Il2CppArray<u8>>, offset: i32);
            ctor fn New_Il2CppString0(sddlForm: __il::Gc<__il::Il2CppString>);
            static fn ParseSddlForm(sddlForm: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn Translate(targetType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Security::Principal::IdentityReference>;
            static fn TryParseAuthority(s: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<u64>) -> bool;
            static fn TryParseSubAuthority(s: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<u32>) -> bool;
            inst fn _ctor_Il2CppArray_i32_1(binaryForm: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) = ".ctor";
            inst fn _ctor_Il2CppString0(sddlForm: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_BinaryLength() -> i32;
            virtual(4) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            static fn op_Equality(left: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>, right: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>) -> bool;
        }
    }
}
