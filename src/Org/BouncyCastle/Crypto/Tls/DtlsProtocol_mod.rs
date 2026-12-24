use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DtlsProtocol")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DtlsProtocol", feature = "Org+BouncyCastle+Crypto+Tls+DtlsProtocol")]
    class DtlsProtocol: __il::Il2CppObject, contract = DtlsProtocol_Methods {
        fields {
            pub mSecureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
        }
        methods {
            static fn ApplyMaxFragmentLengthExtension(recordLayer: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsRecordLayer>, maxFragmentLength: i16);
            static fn EvaluateMaxFragmentLengthExtension(resumedSession: bool, clientExtensions: __il::Gc<crate::System::Collections::IDictionary>, serverExtensions: __il::Gc<crate::System::Collections::IDictionary>, alertDescription: u8) -> i16;
            static fn GenerateCertificate(certificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GenerateSupplementalData(supplementalData: __il::Gc<crate::System::Collections::IList>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            virtual(4) fn ProcessFinished(body: __il::Gc<__il::Il2CppArray<u8>>, expected_verify_data: __il::Gc<__il::Il2CppArray<u8>>);
            static fn ValidateSelectedCipherSuite(selectedCipherSuite: i32, alertDescription: u8);
            inst fn _ctor(secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
        }
    }
}
