use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+CspParameters")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "CspParameters", feature = "System+Security+Cryptography+CspParameters")]
    class CspParameters: __il::Il2CppObject {
        fields {
            pub ProviderType: i32,
            pub ProviderName: __il::Gc<__il::Il2CppString>,
            pub KeyContainerName: __il::Gc<__il::Il2CppString>,
            pub KeyNumber: i32,
            pub m_flags: i32,
        }
        methods {
            ctor fn New_0();
            ctor fn New_i32_1(dwTypeIn: i32);
            ctor fn New_i32_Il2CppString_Il2CppString2(dwTypeIn: i32, strProviderNameIn: __il::Gc<__il::Il2CppString>, strContainerNameIn: __il::Gc<__il::Il2CppString>);
            ctor fn New_i32_Il2CppString_Il2CppString_CspProviderFlags3(providerType: i32, providerName: __il::Gc<__il::Il2CppString>, keyContainerName: __il::Gc<__il::Il2CppString>, flags: crate::System::Security::Cryptography::CspProviderFlags);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(dwTypeIn: i32) = ".ctor";
            inst fn _ctor_i32_Il2CppString_Il2CppString2(dwTypeIn: i32, strProviderNameIn: __il::Gc<__il::Il2CppString>, strContainerNameIn: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_i32_Il2CppString_Il2CppString_CspProviderFlags3(providerType: i32, providerName: __il::Gc<__il::Il2CppString>, keyContainerName: __il::Gc<__il::Il2CppString>, flags: crate::System::Security::Cryptography::CspProviderFlags) = ".ctor";
            inst fn get_Flags() -> crate::System::Security::Cryptography::CspProviderFlags;
            inst fn set_Flags(value: crate::System::Security::Cryptography::CspProviderFlags);
        }
    }
}
