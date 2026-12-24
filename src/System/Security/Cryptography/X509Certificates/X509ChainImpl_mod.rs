use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509ChainImpl")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509ChainImpl", feature = "System+Security+Cryptography+X509Certificates+X509ChainImpl")]
    class X509ChainImpl: __il::Il2CppObject, contract = X509ChainImpl_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            abstract(9) fn AddStatus(errorCode: crate::System::Security::Cryptography::X509Certificates::X509ChainStatusFlags);
            abstract(8) fn Build(certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>) -> bool;
            inst fn Dispose_0() = "Dispose";
            virtual(11) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            virtual(1) fn Finalize();
            ctor fn New();
            abstract(10) fn Reset();
            inst fn ThrowIfContextInvalid();
            inst fn _ctor() = ".ctor";
            abstract(6) fn get_ChainElements() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ChainElementCollection>;
            abstract(7) fn get_ChainPolicy() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ChainPolicy>;
            abstract(5) fn get_IsValid() -> bool;
        }
    }
}
