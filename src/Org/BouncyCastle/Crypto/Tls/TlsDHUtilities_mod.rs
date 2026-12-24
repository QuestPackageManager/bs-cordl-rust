use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsDHUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsDHUtilities", feature = "Org+BouncyCastle+Crypto+Tls+TlsDHUtilities")]
    class TlsDHUtilities: __il::Il2CppObject, contract = TlsDHUtilities_Methods {
        methods {
            static fn AddNegotiatedDheGroupsClientExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>, dheGroups: __il::Gc<__il::Il2CppArray<u8>>);
            static fn AddNegotiatedDheGroupsServerExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>, dheGroup: u8);
            static fn AreCompatibleParameters(a: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>, b: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>) -> bool;
            static fn CalculateDHBasicAgreement(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHPublicKeyParameters>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHPrivateKeyParameters>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn ContainsDheCipherSuites(cipherSuites: __il::Gc<__il::Il2CppArray<i32>>) -> bool;
            static fn CreateNegotiatedDheGroupsClientExtension(dheGroups: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn CreateNegotiatedDheGroupsServerExtension(dheGroup: u8) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn FromHex(hex: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn FromSafeP(hexP: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>;
            static fn GenerateDHKeyPair(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, dhParams: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricCipherKeyPair>;
            static fn GenerateEphemeralClientKeyExchange(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, dhParams: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>, output: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHPrivateKeyParameters>;
            static fn GenerateEphemeralServerKeyExchange(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, dhParams: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>, output: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHPrivateKeyParameters>;
            static fn GetNegotiatedDheGroupsClientExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetNegotiatedDheGroupsServerExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>) -> i16;
            static fn GetParametersForDHEGroup(dheGroup: i16) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>;
            static fn IsDheCipherSuite(cipherSuite: i32) -> bool;
            ctor fn New();
            static fn ReadDHParameter(input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn ReadDHParameters(input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>;
            static fn ReadNegotiatedDheGroupsClientExtension(extensionData: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn ReadNegotiatedDheGroupsServerExtension(extensionData: __il::Gc<__il::Il2CppArray<u8>>) -> u8;
            static fn ReceiveDHParameters(dhVerifier: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsDHVerifier>, input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>;
            static fn WriteDHParameter(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, output: __il::Gc<crate::System::IO::Stream>);
            static fn WriteDHParameters(dhParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>, output: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor() = ".ctor";
        }
    }
}
