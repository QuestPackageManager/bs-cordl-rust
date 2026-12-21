use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509ChainStatus")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509ChainStatus", feature = "System+Security+Cryptography+X509Certificates+X509ChainStatus")]
    struct X509ChainStatus {
        fields {
            pub status: crate::System::Security::Cryptography::X509Certificates::X509ChainStatusFlags,
            pub info: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn GetInformation(flags: crate::System::Security::Cryptography::X509Certificates::X509ChainStatusFlags) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(flag: crate::System::Security::Cryptography::X509Certificates::X509ChainStatusFlags) = ".ctor";
            inst fn get_Status() -> crate::System::Security::Cryptography::X509Certificates::X509ChainStatusFlags;
            inst fn set_Status(value: crate::System::Security::Cryptography::X509Certificates::X509ChainStatusFlags);
            inst fn set_StatusInformation(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
