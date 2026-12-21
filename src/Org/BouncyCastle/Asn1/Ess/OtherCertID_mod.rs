use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Ess+OtherCertID")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Ess", "OtherCertID", feature = "Org+BouncyCastle+Asn1+Ess+OtherCertID")]
    class OtherCertID: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub otherCertHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
            pub issuerSerial: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>,
        }
        methods {
            inst fn GetCertHash() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetInstance(o: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ess::OtherCertID>;
            ctor fn New_AlgorithmIdentifier_Il2CppArray1(algId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, digest: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_AlgorithmIdentifier_Il2CppArray_IssuerSerial2(algId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, digest: __il::Gc<__il::Il2CppArray<u8>>, issuerSerial: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>);
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_AlgorithmIdentifier_Il2CppArray1(algId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, digest: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_AlgorithmIdentifier_Il2CppArray_IssuerSerial2(algId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, digest: __il::Gc<__il::Il2CppArray<u8>>, issuerSerial: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>) = ".ctor";
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn get_AlgorithmHash() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_IssuerSerial() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>;
        }
    }
}
