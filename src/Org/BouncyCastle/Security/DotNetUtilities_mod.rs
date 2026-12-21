use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Security+DotNetUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Security", "DotNetUtilities", feature = "Org+BouncyCastle+Security+DotNetUtilities")]
    class DotNetUtilities: __il::Il2CppObject {
        methods {
            static fn ConvertRSAParametersField(n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, _cordl_size: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn CreateRSAProvider_CspParameters1(rp: crate::System::Security::Cryptography::RSAParameters, csp: __il::Gc<crate::System::Security::Cryptography::CspParameters>) -> __il::Gc<crate::System::Security::Cryptography::RSA> = "CreateRSAProvider";
            static fn CreateRSAProvider_RSAParameters0(rp: crate::System::Security::Cryptography::RSAParameters) -> __il::Gc<crate::System::Security::Cryptography::RSA> = "CreateRSAProvider";
            static fn FromX509Certificate(x509Cert: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>;
            static fn GetDsaKeyPair_DSA0(dsa: __il::Gc<crate::System::Security::Cryptography::DSA>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricCipherKeyPair> = "GetDsaKeyPair";
            static fn GetDsaKeyPair_DSAParameters1(dp: crate::System::Security::Cryptography::DSAParameters) -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricCipherKeyPair> = "GetDsaKeyPair";
            static fn GetDsaPublicKey_DSA0(dsa: __il::Gc<crate::System::Security::Cryptography::DSA>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaPublicKeyParameters> = "GetDsaPublicKey";
            static fn GetDsaPublicKey_DSAParameters1(dp: crate::System::Security::Cryptography::DSAParameters) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaPublicKeyParameters> = "GetDsaPublicKey";
            static fn GetKeyPair(privateKey: __il::Gc<crate::System::Security::Cryptography::AsymmetricAlgorithm>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricCipherKeyPair>;
            static fn GetRsaKeyPair_RSA0(rsa: __il::Gc<crate::System::Security::Cryptography::RSA>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricCipherKeyPair> = "GetRsaKeyPair";
            static fn GetRsaKeyPair_RSAParameters1(rp: crate::System::Security::Cryptography::RSAParameters) -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricCipherKeyPair> = "GetRsaKeyPair";
            static fn GetRsaPublicKey_RSA0(rsa: __il::Gc<crate::System::Security::Cryptography::RSA>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaKeyParameters> = "GetRsaPublicKey";
            static fn GetRsaPublicKey_RSAParameters1(rp: crate::System::Security::Cryptography::RSAParameters) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaKeyParameters> = "GetRsaPublicKey";
            ctor fn New();
            static fn ToRSAParameters_RsaKeyParameters0(rsaKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaKeyParameters>) -> crate::System::Security::Cryptography::RSAParameters = "ToRSAParameters";
            static fn ToRSAParameters_RsaPrivateCrtKeyParameters1(privKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaPrivateCrtKeyParameters>) -> crate::System::Security::Cryptography::RSAParameters = "ToRSAParameters";
            static fn ToRSAParameters_RsaPrivateKeyStructure2(privKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::RsaPrivateKeyStructure>) -> crate::System::Security::Cryptography::RSAParameters = "ToRSAParameters";
            static fn ToRSA_RsaKeyParameters0(rsaKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaKeyParameters>) -> __il::Gc<crate::System::Security::Cryptography::RSA> = "ToRSA";
            static fn ToRSA_RsaKeyParameters_CspParameters1(rsaKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaKeyParameters>, csp: __il::Gc<crate::System::Security::Cryptography::CspParameters>) -> __il::Gc<crate::System::Security::Cryptography::RSA> = "ToRSA";
            static fn ToRSA_RsaPrivateCrtKeyParameters2(privKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaPrivateCrtKeyParameters>) -> __il::Gc<crate::System::Security::Cryptography::RSA> = "ToRSA";
            static fn ToRSA_RsaPrivateCrtKeyParameters_CspParameters3(privKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaPrivateCrtKeyParameters>, csp: __il::Gc<crate::System::Security::Cryptography::CspParameters>) -> __il::Gc<crate::System::Security::Cryptography::RSA> = "ToRSA";
            static fn ToRSA_RsaPrivateKeyStructure4(privKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::RsaPrivateKeyStructure>) -> __il::Gc<crate::System::Security::Cryptography::RSA> = "ToRSA";
            static fn ToRSA_RsaPrivateKeyStructure_CspParameters5(privKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::RsaPrivateKeyStructure>, csp: __il::Gc<crate::System::Security::Cryptography::CspParameters>) -> __il::Gc<crate::System::Security::Cryptography::RSA> = "ToRSA";
            static fn ToX509Certificate_X509Certificate1(x509Cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate> = "ToX509Certificate";
            static fn ToX509Certificate_X509CertificateStructure0(x509Struct: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate> = "ToX509Certificate";
            inst fn _ctor() = ".ctor";
        }
    }
}
