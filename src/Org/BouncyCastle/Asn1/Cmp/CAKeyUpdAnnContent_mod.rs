use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+CAKeyUpdAnnContent")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "CAKeyUpdAnnContent", feature = "Org+BouncyCastle+Asn1+Cmp+CAKeyUpdAnnContent")]
    class CAKeyUpdAnnContent: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub oldWithNew: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CmpCertificate>,
            pub newWithOld: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CmpCertificate>,
            pub newWithNew: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CmpCertificate>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CAKeyUpdAnnContent>;
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            virtual(8) fn get_NewWithNew() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CmpCertificate>;
            virtual(7) fn get_NewWithOld() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CmpCertificate>;
            virtual(6) fn get_OldWithNew() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CmpCertificate>;
        }
    }
}
