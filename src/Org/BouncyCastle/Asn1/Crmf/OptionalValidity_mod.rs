use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Crmf+OptionalValidity")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Crmf", "OptionalValidity", feature = "Org+BouncyCastle+Asn1+Crmf+OptionalValidity")]
    class OptionalValidity: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub notBefore: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>,
            pub notAfter: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::OptionalValidity>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Time_Time1(notBefore: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>, notAfter: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Time_Time1(notBefore: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>, notAfter: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>) = ".ctor";
            virtual(7) fn get_NotAfter() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>;
            virtual(6) fn get_NotBefore() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>;
        }
    }
}
