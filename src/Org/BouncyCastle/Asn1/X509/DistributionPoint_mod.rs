use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+DistributionPoint")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "DistributionPoint", feature = "Org+BouncyCastle+Asn1+X509+DistributionPoint")]
    class DistributionPoint: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub distributionPoint: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DistributionPointName>,
            pub reasons: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::ReasonFlags>,
            pub cRLIssuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DistributionPoint> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DistributionPoint> = "GetInstance";
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DistributionPointName_ReasonFlags_GeneralNames1(distributionPointName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DistributionPointName>, reasons: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::ReasonFlags>, crlIssuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DistributionPointName_ReasonFlags_GeneralNames1(distributionPointName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DistributionPointName>, reasons: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::ReasonFlags>, crlIssuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>) = ".ctor";
            inst fn appendObject(buf: __il::Gc<crate::System::Text::StringBuilder>, sep: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>, val: __il::Gc<__il::Il2CppString>);
            inst fn get_CrlIssuer() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>;
            inst fn get_DistributionPointName() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DistributionPointName>;
            inst fn get_Reasons() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::ReasonFlags>;
        }
    }
}
