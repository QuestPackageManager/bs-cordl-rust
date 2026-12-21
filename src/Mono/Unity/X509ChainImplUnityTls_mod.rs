use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Unity+X509ChainImplUnityTls")]
cordl_type! {
    #[il2cpp("Mono.Unity", "X509ChainImplUnityTls", feature = "Mono+Unity+X509ChainImplUnityTls")]
    class X509ChainImplUnityTls: crate::System::Security::Cryptography::X509Certificates::X509ChainImpl {
        fields {
            pub elements: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ChainElementCollection>,
            pub ownedList: __il::Gc<__il::Il2CppObject>,
            pub nativeCertificateChain: crate::Mono::Unity::UnityTls_unitytls_x509list_ref,
            pub policy: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ChainPolicy>,
            pub chainStatusList: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Security::Cryptography::X509Certificates::X509ChainStatus>>,
            pub reverseOrder: bool,
        }
        methods {
            virtual(9) fn AddStatus(error: crate::System::Security::Cryptography::X509Certificates::X509ChainStatusFlags);
            virtual(8) fn Build(certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>) -> bool;
            virtual(11) fn Dispose(disposing: bool);
            ctor fn New_Il2CppObject_Il2CppObject__cordl_bool1(ownedList: __il::Gc<__il::Il2CppObject>, errorState: __il::Gc<__il::Il2CppObject>, reverseOrder: bool);
            ctor fn New_UnityTls_unitytls_x509list_ref__cordl_bool0(nativeCertificateChain: crate::Mono::Unity::UnityTls_unitytls_x509list_ref, reverseOrder: bool);
            virtual(10) fn Reset();
            inst fn _ctor_Il2CppObject_Il2CppObject__cordl_bool1(ownedList: __il::Gc<__il::Il2CppObject>, errorState: __il::Gc<__il::Il2CppObject>, reverseOrder: bool) = ".ctor";
            inst fn _ctor_UnityTls_unitytls_x509list_ref__cordl_bool0(nativeCertificateChain: crate::Mono::Unity::UnityTls_unitytls_x509list_ref, reverseOrder: bool) = ".ctor";
            virtual(6) fn get_ChainElements() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ChainElementCollection>;
            virtual(7) fn get_ChainPolicy() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ChainPolicy>;
            virtual(5) fn get_IsValid() -> bool;
            inst fn get_NativeCertificateChain() -> crate::Mono::Unity::UnityTls_unitytls_x509list_ref;
        }
    }
}
