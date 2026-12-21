use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+X509SignatureUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509", "X509SignatureUtilities", feature = "Org+BouncyCastle+X509+X509SignatureUtilities")]
    class X509SignatureUtilities: __il::Il2CppObject {
        methods {
            static fn GetDigestAlgName(digestAlgOID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<__il::Il2CppString>;
            static fn GetSignatureName(sigAlgId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            static fn SetSignatureParameters(signature: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>, parameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            inst fn _ctor() = ".ctor";
        }
    }
}
