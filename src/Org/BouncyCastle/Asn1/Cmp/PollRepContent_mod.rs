use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+PollRepContent")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "PollRepContent", feature = "Org+BouncyCastle+Asn1+Cmp+PollRepContent")]
    class PollRepContent: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub certReqId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub checkAfter: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub reason: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiFreeText>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PollRepContent>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerInteger_DerInteger1(certReqId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, checkAfter: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>);
            ctor fn New_DerInteger_DerInteger_PkiFreeText2(certReqId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, checkAfter: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, reason: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiFreeText>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerInteger_DerInteger1(certReqId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, checkAfter: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>) = ".ctor";
            inst fn _ctor_DerInteger_DerInteger_PkiFreeText2(certReqId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, checkAfter: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, reason: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiFreeText>) = ".ctor";
            virtual(6) fn get_CertReqID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            virtual(7) fn get_CheckAfter() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            virtual(8) fn get_Reason() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiFreeText>;
        }
    }
}
