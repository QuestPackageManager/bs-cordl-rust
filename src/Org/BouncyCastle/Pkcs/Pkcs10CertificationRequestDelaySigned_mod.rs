use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkcs+Pkcs10CertificationRequestDelaySigned")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkcs", "Pkcs10CertificationRequestDelaySigned", feature = "Org+BouncyCastle+Pkcs+Pkcs10CertificationRequestDelaySigned")]
    class Pkcs10CertificationRequestDelaySigned: crate::Org::BouncyCastle::Pkcs::Pkcs10CertificationRequest {
        methods {
            inst fn GetDataToSign() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_0();
            ctor fn New_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Il2CppArray1(encoded: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppString_X509Name_AsymmetricKeyParameter_Asn1Set5(signatureAlgorithm: __il::Gc<__il::Il2CppString>, subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>);
            ctor fn New_Il2CppString_X509Name_AsymmetricKeyParameter_Asn1Set_AsymmetricKeyParameter4(signatureAlgorithm: __il::Gc<__il::Il2CppString>, subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, signingKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>);
            ctor fn New_Stream3(input: __il::Gc<crate::System::IO::Stream>);
            inst fn SignRequest_DerBitString1(signedData: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>) = "SignRequest";
            inst fn SignRequest_Il2CppArray0(signedData: __il::Gc<__il::Il2CppArray<u8>>) = "SignRequest";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Il2CppArray1(encoded: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppString_X509Name_AsymmetricKeyParameter_Asn1Set5(signatureAlgorithm: __il::Gc<__il::Il2CppString>, subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) = ".ctor";
            inst fn _ctor_Il2CppString_X509Name_AsymmetricKeyParameter_Asn1Set_AsymmetricKeyParameter4(signatureAlgorithm: __il::Gc<__il::Il2CppString>, subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, signingKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) = ".ctor";
            inst fn _ctor_Stream3(input: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
