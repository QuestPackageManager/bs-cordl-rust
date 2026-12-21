use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Operators+X509Utilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Operators", "X509Utilities", feature = "Org+BouncyCastle+Crypto+Operators+X509Utilities")]
    class X509Utilities: __il::Il2CppObject {
        methods {
            static fn CreatePssParams(hashAlgId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, saltSize: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::RsassaPssParameters>;
            static fn GetAlgNames() -> __il::Gc<crate::System::Collections::IEnumerable>;
            static fn GetAlgorithmOid(algorithmName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            static fn GetDigestAlgName(digestAlgOID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<__il::Il2CppString>;
            static fn GetSigAlgID(sigOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, algorithmName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            static fn GetSignatureName(sigAlgId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
