use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Interface+MonoTlsConnectionInfo")]
cordl_type! {
    #[il2cpp("Mono.Security.Interface", "MonoTlsConnectionInfo", feature = "Mono+Security+Interface+MonoTlsConnectionInfo")]
    class MonoTlsConnectionInfo: __il::Il2CppObject {
        fields {
            pub _CipherSuiteCode_k__BackingField: crate::Mono::Security::Interface::CipherSuiteCode,
            pub _ProtocolVersion_k__BackingField: crate::Mono::Security::Interface::TlsProtocols,
            pub _PeerDomainName_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_CipherSuiteCode() -> crate::Mono::Security::Interface::CipherSuiteCode;
            inst fn get_ProtocolVersion() -> crate::Mono::Security::Interface::TlsProtocols;
            inst fn set_CipherSuiteCode(value: crate::Mono::Security::Interface::CipherSuiteCode);
            inst fn set_PeerDomainName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ProtocolVersion(value: crate::Mono::Security::Interface::TlsProtocols);
        }
    }
}
