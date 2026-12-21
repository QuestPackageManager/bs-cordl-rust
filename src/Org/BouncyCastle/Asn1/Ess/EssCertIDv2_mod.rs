use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Ess+EssCertIDv2")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Ess", "EssCertIDv2", feature = "Org+BouncyCastle+Asn1+Ess+EssCertIDv2")]
    class EssCertIDv2: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub hashAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub certHash: __il::Gc<__il::Il2CppArray<u8>>,
            pub issuerSerial: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>,
        }
        methods {
            inst fn GetCertHash() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ess::EssCertIDv2>;
            ctor fn New_AlgorithmIdentifier_Il2CppArray2(algId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, certHash: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_AlgorithmIdentifier_Il2CppArray_IssuerSerial4(algId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, certHash: __il::Gc<__il::Il2CppArray<u8>>, issuerSerial: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>);
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Il2CppArray1(certHash: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppArray_IssuerSerial3(certHash: __il::Gc<__il::Il2CppArray<u8>>, issuerSerial: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_AlgorithmIdentifier_Il2CppArray2(algId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, certHash: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_AlgorithmIdentifier_Il2CppArray_IssuerSerial4(algId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, certHash: __il::Gc<__il::Il2CppArray<u8>>, issuerSerial: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>) = ".ctor";
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Il2CppArray1(certHash: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppArray_IssuerSerial3(certHash: __il::Gc<__il::Il2CppArray<u8>>, issuerSerial: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>) = ".ctor";
            inst fn get_HashAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_IssuerSerial() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>;
        }
    }
}
