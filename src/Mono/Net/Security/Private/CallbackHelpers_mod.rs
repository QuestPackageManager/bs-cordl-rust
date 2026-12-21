use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Net+Security+Private+CallbackHelpers")]
cordl_type! {
    #[il2cpp("Mono.Net.Security.Private", "CallbackHelpers", feature = "Mono+Net+Security+Private+CallbackHelpers")]
    class CallbackHelpers: __il::Il2CppObject {
        methods {
            static fn MonoToInternal(callback: __il::Gc<crate::Mono::Security::Interface::MonoLocalCertificateSelectionCallback>) -> __il::Gc<crate::System::Net::Security::LocalCertSelectionCallback>;
            static fn PublicToMono(callback: __il::Gc<crate::System::Net::Security::RemoteCertificateValidationCallback>) -> __il::Gc<crate::Mono::Security::Interface::MonoRemoteCertificateValidationCallback>;
        }
    }
}
