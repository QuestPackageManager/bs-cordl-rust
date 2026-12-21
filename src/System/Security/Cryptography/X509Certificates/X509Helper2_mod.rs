use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509Helper2")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509Helper2", feature = "System+Security+Cryptography+X509Certificates+X509Helper2")]
    class X509Helper2: __il::Il2CppObject {
        methods {
            static fn CreateChainImpl(useMachineContext: bool) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ChainImpl>;
            static fn GetInvalidChainContextException() -> __il::Gc<crate::System::Exception>;
            static fn GetMonoCertificate(certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>) -> __il::Gc<crate::Mono::Security::X509::X509Certificate>;
            static fn IsValid(_cordl_impl: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ChainImpl>) -> bool;
            static fn ThrowIfContextInvalid(_cordl_impl: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ChainImpl>);
        }
    }
}
