use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Ess+EssCertID")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Ess", "EssCertID", feature = "Org+BouncyCastle+Asn1+Ess+EssCertID")]
    class EssCertID: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub certHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub issuerSerial: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>,
        }
        methods {
            inst fn GetCertHash() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetInstance(o: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ess::EssCertID>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Il2CppArray1(hash: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppArray_IssuerSerial2(hash: __il::Gc<__il::Il2CppArray<u8>>, issuerSerial: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Il2CppArray1(hash: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppArray_IssuerSerial2(hash: __il::Gc<__il::Il2CppArray<u8>>, issuerSerial: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>) = ".ctor";
            inst fn get_IssuerSerial() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>;
        }
    }
}
