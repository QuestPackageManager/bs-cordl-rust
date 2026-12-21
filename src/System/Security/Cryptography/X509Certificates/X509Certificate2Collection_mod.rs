use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509Certificate2Collection"
)]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509Certificate2Collection", feature = "System+Security+Cryptography+X509Certificates+X509Certificate2Collection")]
    class X509Certificate2Collection: crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection {
        methods {
            inst fn Add(certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>) -> i32;
            inst fn AddRange(certificates: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Collection>);
            inst fn Contains(certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>) -> bool;
            inst fn Find(findType: crate::System::Security::Cryptography::X509Certificates::X509FindType, findValue: __il::Gc<__il::Il2CppObject>, validOnly: bool) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Collection>;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Enumerator>;
            inst fn GetKeyIdentifier(x: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New_0();
            ctor fn New_X509Certificate2Collection1(certificates: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Collection>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_X509Certificate2Collection1(certificates: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Collection>) = ".ctor";
            inst fn get_Item(index: i32) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>;
        }
    }
}
