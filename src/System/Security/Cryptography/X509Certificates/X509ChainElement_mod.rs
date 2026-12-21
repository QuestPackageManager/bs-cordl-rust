use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509ChainElement")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509ChainElement", feature = "System+Security+Cryptography+X509Certificates+X509ChainElement")]
    class X509ChainElement: __il::Il2CppObject {
        fields {
            pub certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>,
            pub status: __il::Gc<__il::Il2CppArray<crate::System::Security::Cryptography::X509Certificates::X509ChainStatus>>,
            pub info: __il::Gc<__il::Il2CppString>,
            pub compressed_status_flags: crate::System::Security::Cryptography::X509Certificates::X509ChainStatusFlags,
        }
        methods {
            inst fn Count(flags: crate::System::Security::Cryptography::X509Certificates::X509ChainStatusFlags) -> i32;
            ctor fn New(certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>);
            inst fn Set(status: __il::Gc<__il::Il2CppArray<crate::System::Security::Cryptography::X509Certificates::X509ChainStatus>>, position: __il::ByRefMut<i32>, flags: crate::System::Security::Cryptography::X509Certificates::X509ChainStatusFlags, mask: crate::System::Security::Cryptography::X509Certificates::X509ChainStatusFlags);
            inst fn UncompressFlags();
            inst fn _ctor(certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>) = ".ctor";
            inst fn get_Certificate() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>;
            inst fn get_ChainElementStatus() -> __il::Gc<__il::Il2CppArray<crate::System::Security::Cryptography::X509Certificates::X509ChainStatus>>;
            inst fn get_StatusFlags() -> crate::System::Security::Cryptography::X509Certificates::X509ChainStatusFlags;
            inst fn set_StatusFlags(value: crate::System::Security::Cryptography::X509Certificates::X509ChainStatusFlags);
        }
    }
}
