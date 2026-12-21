use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Net+Security+MonoTlsProviderFactory")]
cordl_type! {
    #[il2cpp("Mono.Net.Security", "MonoTlsProviderFactory", feature = "Mono+Net+Security+MonoTlsProviderFactory")]
    class MonoTlsProviderFactory: __il::Il2CppObject {
        methods {
            static fn CreateDefaultProviderImpl() -> __il::Gc<crate::Mono::Net::Security::MobileTlsProvider>;
            static fn GetProvider() -> __il::Gc<crate::Mono::Net::Security::MobileTlsProvider>;
            static fn GetProviderInternal() -> __il::Gc<crate::Mono::Net::Security::MobileTlsProvider>;
            static fn InitializeInternal();
            static fn InitializeProviderRegistration();
            static fn LookupProvider(name: __il::Gc<__il::Il2CppString>, throwOnError: bool) -> __il::Gc<crate::Mono::Net::Security::MobileTlsProvider>;
            static fn PopulateProviders();
            static fn PopulateUnityProviders();
        }
    }
}
