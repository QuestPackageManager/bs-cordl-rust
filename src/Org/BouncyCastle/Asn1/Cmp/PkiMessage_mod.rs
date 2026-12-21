use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+PkiMessage")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "PkiMessage", feature = "Org+BouncyCastle+Asn1+Cmp+PkiMessage")]
    class PkiMessage: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub header: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeader>,
            pub body: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiBody>,
            pub protection: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
            pub extraCerts: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            virtual(9) fn GetExtraCerts() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CmpCertificate>>>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiMessage>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_PkiHeader_PkiBody3(header: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeader>, body: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiBody>);
            ctor fn New_PkiHeader_PkiBody_DerBitString2(header: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeader>, body: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiBody>, protection: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>);
            ctor fn New_PkiHeader_PkiBody_DerBitString_Il2CppArray1(header: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeader>, body: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiBody>, protection: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>, extraCerts: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CmpCertificate>>>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_PkiHeader_PkiBody3(header: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeader>, body: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiBody>) = ".ctor";
            inst fn _ctor_PkiHeader_PkiBody_DerBitString2(header: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeader>, body: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiBody>, protection: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>) = ".ctor";
            inst fn _ctor_PkiHeader_PkiBody_DerBitString_Il2CppArray1(header: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeader>, body: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiBody>, protection: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>, extraCerts: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CmpCertificate>>>) = ".ctor";
            virtual(7) fn get_Body() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiBody>;
            virtual(6) fn get_Header() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeader>;
            virtual(8) fn get_Protection() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
        }
    }
}
