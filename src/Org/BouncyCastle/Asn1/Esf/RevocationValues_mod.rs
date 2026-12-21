use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Esf+RevocationValues")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Esf", "RevocationValues", feature = "Org+BouncyCastle+Asn1+Esf+RevocationValues")]
    class RevocationValues: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub crlVals: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
            pub ocspVals: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
            pub otherRevVals: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherRevVals>,
        }
        methods {
            inst fn GetCrlVals() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::CertificateList>>>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::RevocationValues>;
            inst fn GetOcspVals() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::BasicOcspResponse>>>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_IEnumerable_IEnumerable_OtherRevVals2(crlVals: __il::Gc<crate::System::Collections::IEnumerable>, ocspVals: __il::Gc<crate::System::Collections::IEnumerable>, otherRevVals: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherRevVals>);
            ctor fn New_Il2CppArray_Il2CppArray_OtherRevVals1(crlVals: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::CertificateList>>>, ocspVals: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::BasicOcspResponse>>>, otherRevVals: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherRevVals>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_IEnumerable_IEnumerable_OtherRevVals2(crlVals: __il::Gc<crate::System::Collections::IEnumerable>, ocspVals: __il::Gc<crate::System::Collections::IEnumerable>, otherRevVals: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherRevVals>) = ".ctor";
            inst fn _ctor_Il2CppArray_Il2CppArray_OtherRevVals1(crlVals: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::CertificateList>>>, ocspVals: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::BasicOcspResponse>>>, otherRevVals: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherRevVals>) = ".ctor";
            inst fn get_OtherRevVals() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherRevVals>;
        }
    }
}
