use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkCredential")]
cordl_type! {
    #[il2cpp("System.Net", "NetworkCredential", feature = "System+Net+NetworkCredential")]
    class NetworkCredential: __il::Il2CppObject {
        implements {
            crate::System::Net::ICredentials,
        }
        fields {
            pub m_domain: __il::Gc<__il::Il2CppString>,
            pub m_userName: __il::Gc<__il::Il2CppString>,
            pub m_password: __il::Gc<crate::System::Security::SecureString>,
        }
        methods {
            inst fn GetCredential(uri: __il::Gc<crate::System::Uri>, authType: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Net::NetworkCredential>;
            inst fn InternalGetDomain() -> __il::Gc<__il::Il2CppString>;
            inst fn InternalGetPassword() -> __il::Gc<__il::Il2CppString>;
            inst fn InternalGetUserName() -> __il::Gc<__il::Il2CppString>;
            ctor fn New_Il2CppString1(userName: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppString>, domain: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppString0(userName: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_Il2CppString1(userName: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppString>, domain: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString0(userName: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Domain() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Password() -> __il::Gc<__il::Il2CppString>;
            inst fn get_UserName() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Domain(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Password(value: __il::Gc<__il::Il2CppString>);
            inst fn set_UserName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
