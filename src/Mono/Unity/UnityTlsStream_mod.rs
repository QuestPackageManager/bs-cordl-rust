use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Unity+UnityTlsStream")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTlsStream", feature = "Mono+Unity+UnityTlsStream")]
    class UnityTlsStream: crate::Mono::Net::Security::MobileAuthenticatedStream {
        methods {
            virtual(45) fn CreateContext(options: __il::Gc<crate::Mono::Net::Security::MonoSslAuthenticationOptions>) -> __il::Gc<crate::Mono::Net::Security::MobileTlsContext>;
            ctor fn New(innerStream: __il::Gc<crate::System::IO::Stream>, leaveInnerStreamOpen: bool, owner: __il::Gc<crate::System::Net::Security::SslStream>, settings: __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>, provider: __il::Gc<crate::Mono::Net::Security::MobileTlsProvider>);
            inst fn _ctor(innerStream: __il::Gc<crate::System::IO::Stream>, leaveInnerStreamOpen: bool, owner: __il::Gc<crate::System::Net::Security::SslStream>, settings: __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>, provider: __il::Gc<crate::Mono::Net::Security::MobileTlsProvider>) = ".ctor";
        }
    }
}
