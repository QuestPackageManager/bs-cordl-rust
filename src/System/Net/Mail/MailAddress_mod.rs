use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Mail+MailAddress")]
cordl_type! {
    #[il2cpp("System.Net.Mail", "MailAddress", feature = "System+Net+Mail+MailAddress")]
    class MailAddress: __il::Il2CppObject {
        fields {
            pub _displayNameEncoding: __il::Gc<crate::System::Text::Encoding>,
            pub _displayName: __il::Gc<__il::Il2CppString>,
            pub _userName: __il::Gc<__il::Il2CppString>,
            pub _host: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_Il2CppString1(address: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Encoding2(address: __il::Gc<__il::Il2CppString>, displayName: __il::Gc<__il::Il2CppString>, displayNameEncoding: __il::Gc<crate::System::Text::Encoding>);
            ctor fn New_Il2CppString_Il2CppString0(displayName: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, domain: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Il2CppString1(address: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Encoding2(address: __il::Gc<__il::Il2CppString>, displayName: __il::Gc<__il::Il2CppString>, displayNameEncoding: __il::Gc<crate::System::Text::Encoding>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString0(displayName: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, domain: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Address() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DisplayName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SmtpAddress() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
