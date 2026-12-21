use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Net+Security+SystemCertificateValidator")]
cordl_type! {
    #[il2cpp("Mono.Net.Security", "SystemCertificateValidator", feature = "Mono+Net+Security+SystemCertificateValidator")]
    class SystemCertificateValidator: __il::Il2CppObject {
        methods {
            static fn NeedsChain(settings: __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>) -> bool;
        }
    }
}
