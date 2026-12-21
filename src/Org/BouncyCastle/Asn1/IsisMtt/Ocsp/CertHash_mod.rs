use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+IsisMtt+Ocsp+CertHash")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.IsisMtt.Ocsp", "CertHash", feature = "Org+BouncyCastle+Asn1+IsisMtt+Ocsp+CertHash")]
    class CertHash: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub hashAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub certificateHash: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::IsisMtt::Ocsp::CertHash>;
            ctor fn New_AlgorithmIdentifier_Il2CppArray1(hashAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, certificateHash: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_AlgorithmIdentifier_Il2CppArray1(hashAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, certificateHash: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn get_CertificateHash() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_HashAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
        }
    }
}
