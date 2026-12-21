use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Ocsp+OcspUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Ocsp", "OcspUtilities", feature = "Org+BouncyCastle+Ocsp+OcspUtilities")]
    class OcspUtilities: __il::Il2CppObject {
        methods {
            static fn GetAlgorithmName(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<__il::Il2CppString>;
            static fn GetAlgorithmOid(algorithmName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            static fn GetSigAlgID(sigOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_AlgNames() -> __il::Gc<crate::System::Collections::IEnumerable>;
        }
    }
}
