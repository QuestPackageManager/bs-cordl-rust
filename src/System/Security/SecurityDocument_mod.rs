use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+SecurityDocument")]
cordl_type! {
    #[il2cpp("System.Security", "SecurityDocument", feature = "System+Security+SecurityDocument")]
    class SecurityDocument: __il::Il2CppObject {
        fields {
            pub m_data: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn AddString(str: __il::Gc<__il::Il2CppString>, position: __il::ByRefMut<i32>);
            inst fn AddToken(b: u8, position: __il::ByRefMut<i32>);
            inst fn AppendString(str: __il::Gc<__il::Il2CppString>, position: __il::ByRefMut<i32>);
            static fn EncodedStringSize(str: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn GetElement(position: i32, bCreate: bool) -> __il::Gc<crate::System::Security::SecurityElement>;
            inst fn GetRootElement() -> __il::Gc<crate::System::Security::SecurityElement>;
            inst fn GetString(position: __il::ByRefMut<i32>, bCreate: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn GuaranteeSize(_cordl_size: i32);
            inst fn InternalGetElement(position: __il::ByRefMut<i32>, bCreate: bool) -> __il::Gc<crate::System::Security::SecurityElement>;
            ctor fn New(numData: i32);
            inst fn _ctor(numData: i32) = ".ctor";
        }
    }
}
