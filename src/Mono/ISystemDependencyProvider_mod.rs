use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+ISystemDependencyProvider")]
cordl_type! {
    #[il2cpp("Mono", "ISystemDependencyProvider", feature = "Mono+ISystemDependencyProvider")]
    interface ISystemDependencyProvider, contract = ISystemDependencyProvider_Methods {
        methods {
            virtual(0) fn get_CertificateProvider() -> __il::Gc<crate::Mono::ISystemCertificateProvider>;
        }
    }
}
