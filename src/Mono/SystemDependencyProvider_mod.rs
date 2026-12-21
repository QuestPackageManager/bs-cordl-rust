use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+SystemDependencyProvider")]
cordl_type! {
    #[il2cpp("Mono", "SystemDependencyProvider", feature = "Mono+SystemDependencyProvider")]
    class SystemDependencyProvider: __il::Il2CppObject {
        implements {
            crate::Mono::ISystemDependencyProvider,
        }
        fields {
            pub _CertificateProvider_k__BackingField: __il::Gc<crate::Mono::SystemCertificateProvider>,
        }
        methods {
            static fn Initialize();
            inst fn Mono_ISystemDependencyProvider_get_CertificateProvider() -> __il::Gc<crate::Mono::ISystemCertificateProvider> = "Mono.ISystemDependencyProvider.get_CertificateProvider";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_CertificateProvider() -> __il::Gc<crate::Mono::SystemCertificateProvider>;
            static fn get_Instance() -> __il::Gc<crate::Mono::SystemDependencyProvider>;
            inst fn get_X509Pal() -> __il::Gc<crate::Mono::X509PalImpl>;
        }
    }
}
