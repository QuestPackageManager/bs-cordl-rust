use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkcs+Pkcs10CertificationRequest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkcs", "Pkcs10CertificationRequest", feature = "Org+BouncyCastle+Pkcs+Pkcs10CertificationRequest")]
    class Pkcs10CertificationRequest: crate::Org::BouncyCastle::Asn1::Pkcs::CertificationRequest {
        methods {
            static fn CreatePssParams(hashAlgId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, saltSize: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::RsassaPssParameters>;
            static fn GetDigestAlgName(digestAlgOID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetPublicKey() -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>;
            static fn GetSignatureName(sigAlgId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) -> __il::Gc<__il::Il2CppString>;
            inst fn Init(signatureFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>, subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>);
            ctor fn New_0();
            ctor fn New_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_ISignatureFactory_X509Name_AsymmetricKeyParameter_Asn1Set6(signatureFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>, subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>);
            ctor fn New_ISignatureFactory_X509Name_AsymmetricKeyParameter_Asn1Set_AsymmetricKeyParameter5(signatureFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>, subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, signingKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>);
            ctor fn New_Il2CppArray1(encoded: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppString_X509Name_AsymmetricKeyParameter_Asn1Set_AsymmetricKeyParameter4(signatureAlgorithm: __il::Gc<__il::Il2CppString>, subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, signingKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>);
            ctor fn New_Stream3(input: __il::Gc<crate::System::IO::Stream>);
            inst fn SetSignatureParameters(signature: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>, asn1Params: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            inst fn Verify_0() -> bool = "Verify";
            inst fn Verify_AsymmetricKeyParameter1(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> bool = "Verify";
            inst fn Verify_IVerifierFactory3(verifier: __il::Gc<crate::Org::BouncyCastle::Crypto::IVerifierFactory>) -> bool = "Verify";
            inst fn Verify_IVerifierFactoryProvider2(verifierProvider: __il::Gc<crate::Org::BouncyCastle::Crypto::IVerifierFactoryProvider>) -> bool = "Verify";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_ISignatureFactory_X509Name_AsymmetricKeyParameter_Asn1Set6(signatureFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>, subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) = ".ctor";
            inst fn _ctor_ISignatureFactory_X509Name_AsymmetricKeyParameter_Asn1Set_AsymmetricKeyParameter5(signatureFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>, subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, signingKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) = ".ctor";
            inst fn _ctor_Il2CppArray1(encoded: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppString_X509Name_AsymmetricKeyParameter_Asn1Set_AsymmetricKeyParameter4(signatureAlgorithm: __il::Gc<__il::Il2CppString>, subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, signingKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) = ".ctor";
            inst fn _ctor_Stream3(input: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
