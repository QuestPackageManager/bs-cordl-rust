use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509Chain")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509Chain", feature = "System+Security+Cryptography+X509Certificates+X509Chain")]
    class X509Chain: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _cordl_impl: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ChainImpl>,
        }
        methods {
            inst fn Build(certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>) -> bool;
            static fn Create() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Chain>;
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            virtual(1) fn Finalize();
            ctor fn New_0();
            ctor fn New_IntPtr3(chainContext: crate::System::IntPtr);
            ctor fn New_X509ChainImpl2(_cordl_impl: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ChainImpl>);
            ctor fn New__cordl_bool1(useMachineContext: bool);
            inst fn Reset();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IntPtr3(chainContext: crate::System::IntPtr) = ".ctor";
            inst fn _ctor_X509ChainImpl2(_cordl_impl: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ChainImpl>) = ".ctor";
            inst fn _ctor__cordl_bool1(useMachineContext: bool) = ".ctor";
            inst fn get_ChainElements() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ChainElementCollection>;
            inst fn get_ChainPolicy() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ChainPolicy>;
            inst fn get_Impl() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ChainImpl>;
        }
    }
}
