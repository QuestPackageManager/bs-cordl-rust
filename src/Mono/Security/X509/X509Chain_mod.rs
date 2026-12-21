use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+X509+X509Chain")]
cordl_type! {
    #[il2cpp("Mono.Security.X509", "X509Chain", feature = "Mono+Security+X509+X509Chain")]
    class X509Chain: __il::Il2CppObject {
        fields {
            pub roots: __il::Gc<crate::Mono::Security::X509::X509CertificateCollection>,
            pub certs: __il::Gc<crate::Mono::Security::X509::X509CertificateCollection>,
            pub _root: __il::Gc<crate::Mono::Security::X509::X509Certificate>,
            pub _chain: __il::Gc<crate::Mono::Security::X509::X509CertificateCollection>,
            pub _status: crate::Mono::Security::X509::X509ChainStatusFlags,
        }
        methods {
            inst fn Build(leaf: __il::Gc<crate::Mono::Security::X509::X509Certificate>) -> bool;
            inst fn FindCertificateParent(child: __il::Gc<crate::Mono::Security::X509::X509Certificate>) -> __il::Gc<crate::Mono::Security::X509::X509Certificate>;
            inst fn FindCertificateRoot(potentialRoot: __il::Gc<crate::Mono::Security::X509::X509Certificate>) -> __il::Gc<crate::Mono::Security::X509::X509Certificate>;
            inst fn IsParent(child: __il::Gc<crate::Mono::Security::X509::X509Certificate>, parent: __il::Gc<crate::Mono::Security::X509::X509Certificate>) -> bool;
            inst fn IsTrusted(potentialTrusted: __il::Gc<crate::Mono::Security::X509::X509Certificate>) -> bool;
            inst fn IsValid(cert: __il::Gc<crate::Mono::Security::X509::X509Certificate>) -> bool;
            inst fn LoadCertificates(collection: __il::Gc<crate::Mono::Security::X509::X509CertificateCollection>);
            ctor fn New();
            inst fn Reset();
            inst fn _ctor() = ".ctor";
            inst fn get_TrustAnchors() -> __il::Gc<crate::Mono::Security::X509::X509CertificateCollection>;
        }
    }
}
