use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Interface+MonoTlsProvider")]
cordl_type! {
    #[il2cpp("Mono.Security.Interface", "MonoTlsProvider", feature = "Mono+Security+Interface+MonoTlsProvider")]
    class MonoTlsProvider: __il::Il2CppObject, contract = MonoTlsProvider_Methods {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            abstract(4) fn get_ID() -> crate::System::Guid;
            abstract(5) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            abstract(9) fn get_SupportedProtocols() -> crate::System::Security::Authentication::SslProtocols;
            abstract(10) fn get_SupportsCleanShutdown() -> bool;
            abstract(7) fn get_SupportsConnectionInfo() -> bool;
            abstract(8) fn get_SupportsMonoExtensions() -> bool;
            abstract(6) fn get_SupportsSslStream() -> bool;
        }
    }
}
