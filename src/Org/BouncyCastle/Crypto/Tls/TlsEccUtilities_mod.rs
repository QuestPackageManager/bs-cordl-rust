use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsEccUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsEccUtilities", feature = "Org+BouncyCastle+Crypto+Tls+TlsEccUtilities")]
    class TlsEccUtilities: __il::Il2CppObject, contract = TlsEccUtilities_Methods {
        methods {
            static fn AddSupportedEllipticCurvesExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>, namedCurves: __il::Gc<__il::Il2CppArray<i32>>);
            static fn AddSupportedPointFormatsExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>, ecPointFormats: __il::Gc<__il::Il2CppArray<u8>>);
            static fn AreOnSameCurve(a: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>, b: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>) -> bool;
            static fn CalculateECDHBasicAgreement(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn CheckNamedCurve(namedCurves: __il::Gc<__il::Il2CppArray<i32>>, namedCurve: i32);
            static fn ContainsEccCipherSuites(cipherSuites: __il::Gc<__il::Il2CppArray<i32>>) -> bool;
            static fn CreateSupportedEllipticCurvesExtension(namedCurves: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn CreateSupportedPointFormatsExtension(ecPointFormats: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn DeserializeECFieldElement(fieldSize: i32, encoding: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn DeserializeECPoint(ecPointFormats: __il::Gc<__il::Il2CppArray<u8>>, curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, encoding: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            static fn DeserializeECPublicKey(ecPointFormats: __il::Gc<__il::Il2CppArray<u8>>, curve_params: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>, encoding: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>;
            static fn GenerateECKeyPair(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, ecParams: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricCipherKeyPair>;
            static fn GenerateEphemeralClientKeyExchange(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, ecPointFormats: __il::Gc<__il::Il2CppArray<u8>>, ecParams: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>, output: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>;
            static fn GenerateEphemeralServerKeyExchange(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, namedCurves: __il::Gc<__il::Il2CppArray<i32>>, ecPointFormats: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>;
            static fn GetNameOfNamedCurve(namedCurve: i32) -> __il::Gc<__il::Il2CppString>;
            static fn GetParametersForNamedCurve(namedCurve: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>;
            static fn GetSupportedEllipticCurvesExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<__il::Il2CppArray<i32>>;
            static fn GetSupportedPointFormatsExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn HasAnySupportedNamedCurves() -> bool;
            static fn IsCompressionPreferred(ecPointFormats: __il::Gc<__il::Il2CppArray<u8>>, compressionFormat: u8) -> bool;
            static fn IsEccCipherSuite(cipherSuite: i32) -> bool;
            static fn IsSupportedNamedCurve(namedCurve: i32) -> bool;
            ctor fn New();
            static fn ReadECExponent(fieldSize: i32, input: __il::Gc<crate::System::IO::Stream>) -> i32;
            static fn ReadECFieldElement(fieldSize: i32, input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn ReadECParameter(input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn ReadECParameters(namedCurves: __il::Gc<__il::Il2CppArray<i32>>, ecPointFormats: __il::Gc<__il::Il2CppArray<u8>>, input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>;
            static fn ReadSupportedEllipticCurvesExtension(extensionData: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<i32>>;
            static fn ReadSupportedPointFormatsExtension(extensionData: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn SerializeECFieldElement(fieldSize: i32, x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn SerializeECPoint(ecPointFormats: __il::Gc<__il::Il2CppArray<u8>>, point: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn SerializeECPublicKey(ecPointFormats: __il::Gc<__il::Il2CppArray<u8>>, keyParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn ValidateECPublicKey(key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>;
            static fn WriteECExponent(k: i32, output: __il::Gc<crate::System::IO::Stream>);
            static fn WriteECFieldElement_ECFieldElement_Stream0(x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, output: __il::Gc<crate::System::IO::Stream>) = "WriteECFieldElement";
            static fn WriteECFieldElement_i32_BigInteger_Stream1(fieldSize: i32, x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, output: __il::Gc<crate::System::IO::Stream>) = "WriteECFieldElement";
            static fn WriteECParameter(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, output: __il::Gc<crate::System::IO::Stream>);
            static fn WriteECPoint(ecPointFormats: __il::Gc<__il::Il2CppArray<u8>>, point: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, output: __il::Gc<crate::System::IO::Stream>);
            static fn WriteExplicitECParameters(ecPointFormats: __il::Gc<__il::Il2CppArray<u8>>, ecParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>, output: __il::Gc<crate::System::IO::Stream>);
            static fn WriteNamedECParameters(namedCurve: i32, output: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor() = ".ctor";
        }
    }
}
