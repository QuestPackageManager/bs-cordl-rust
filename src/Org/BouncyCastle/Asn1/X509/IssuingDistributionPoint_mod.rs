use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+IssuingDistributionPoint")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "IssuingDistributionPoint", feature = "Org+BouncyCastle+Asn1+X509+IssuingDistributionPoint")]
    class IssuingDistributionPoint: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub _distributionPoint: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DistributionPointName>,
            pub _onlyContainsUserCerts: bool,
            pub _onlyContainsCACerts: bool,
            pub _onlySomeReasons: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::ReasonFlags>,
            pub _indirectCRL: bool,
            pub _onlyContainsAttributeCerts: bool,
            pub seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuingDistributionPoint> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuingDistributionPoint> = "GetInstance";
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DistributionPointName__cordl_bool__cordl_bool_ReasonFlags__cordl_bool__cordl_bool0(distributionPoint: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DistributionPointName>, onlyContainsUserCerts: bool, onlyContainsCACerts: bool, onlySomeReasons: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::ReasonFlags>, indirectCRL: bool, onlyContainsAttributeCerts: bool);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DistributionPointName__cordl_bool__cordl_bool_ReasonFlags__cordl_bool__cordl_bool0(distributionPoint: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DistributionPointName>, onlyContainsUserCerts: bool, onlyContainsCACerts: bool, onlySomeReasons: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::ReasonFlags>, indirectCRL: bool, onlyContainsAttributeCerts: bool) = ".ctor";
            inst fn appendObject(buf: __il::Gc<crate::System::Text::StringBuilder>, sep: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>, val: __il::Gc<__il::Il2CppString>);
            inst fn get_DistributionPoint() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DistributionPointName>;
            inst fn get_IsIndirectCrl() -> bool;
            inst fn get_OnlyContainsAttributeCerts() -> bool;
            inst fn get_OnlyContainsCACerts() -> bool;
            inst fn get_OnlyContainsUserCerts() -> bool;
            inst fn get_OnlySomeReasons() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::ReasonFlags>;
        }
    }
}
