use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Interface+MonoTlsProviderFactory")]
cordl_type! {
    #[il2cpp("Mono.Security.Interface", "MonoTlsProviderFactory", feature = "Mono+Security+Interface+MonoTlsProviderFactory")]
    class MonoTlsProviderFactory: __il::Il2CppObject {
        methods {
            static fn GetProvider() -> __il::Gc<crate::Mono::Security::Interface::MonoTlsProvider>;
        }
    }
}
