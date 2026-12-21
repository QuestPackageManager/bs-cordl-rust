use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Mail+MailAddressParser")]
cordl_type! {
    #[il2cpp("System.Net.Mail", "MailAddressParser", feature = "System+Net+Mail+MailAddressParser")]
    class MailAddressParser: __il::Il2CppObject {
        methods {
            static fn NormalizeOrThrow(input: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn ParseAddress_Il2CppString0(data: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Net::Mail::MailAddress> = "ParseAddress";
            static fn ParseAddress__cordl_bool_ByRefMut1(data: __il::Gc<__il::Il2CppString>, expectMultipleAddresses: bool, index: __il::ByRefMut<i32>) -> __il::Gc<crate::System::Net::Mail::MailAddress> = "ParseAddress";
            static fn ParseDisplayName(data: __il::Gc<__il::Il2CppString>, index: __il::ByRefMut<i32>, expectMultipleAddresses: bool) -> __il::Gc<__il::Il2CppString>;
            static fn ParseDomain(data: __il::Gc<__il::Il2CppString>, index: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppString>;
            static fn ParseLocalPart(data: __il::Gc<__il::Il2CppString>, index: __il::ByRefMut<i32>, expectAngleBracket: bool, expectMultipleAddresses: bool) -> __il::Gc<__il::Il2CppString>;
            static fn ReadCfwsAndThrowIfIncomplete(data: __il::Gc<__il::Il2CppString>, index: i32) -> i32;
        }
    }
}
