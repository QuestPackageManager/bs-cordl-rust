use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+X509Utilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509", "X509Utilities", feature = "Org+BouncyCastle+X509+X509Utilities")]
    class X509Utilities: __il::Il2CppObject {
        methods {
            static fn CreatePssParams(hashAlgId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, saltSize: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::RsassaPssParameters>;
            static fn GetAlgNames() -> __il::Gc<crate::System::Collections::IEnumerable>;
            static fn GetAlgorithmOid(algorithmName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            static fn GetSigAlgID(sigOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, algorithmName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            static fn GetSignatureForObject(sigOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, sigName: __il::Gc<__il::Il2CppString>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, ae: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
