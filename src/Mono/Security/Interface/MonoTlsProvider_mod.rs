use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Interface+MonoTlsProvider")]
cordl_type! {
    #[il2cpp("Mono.Security.Interface", "MonoTlsProvider", feature = "Mono+Security+Interface+MonoTlsProvider")]
    class MonoTlsProvider: __il::Il2CppObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_ID() -> crate::System::Guid;
            virtual(5) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn get_SupportedProtocols() -> crate::System::Security::Authentication::SslProtocols;
            virtual(10) fn get_SupportsCleanShutdown() -> bool;
            virtual(7) fn get_SupportsConnectionInfo() -> bool;
            virtual(8) fn get_SupportsMonoExtensions() -> bool;
            virtual(6) fn get_SupportsSslStream() -> bool;
        }
    }
}
