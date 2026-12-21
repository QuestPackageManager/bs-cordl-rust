use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+GeneralSubtree")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "GeneralSubtree", feature = "Org+BouncyCastle+Asn1+X509+GeneralSubtree")]
    class GeneralSubtree: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub baseName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>,
            pub minimum: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub maximum: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(o: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralSubtree> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralSubtree> = "GetInstance";
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_GeneralName2(baseName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>);
            ctor fn New_GeneralName_BigInteger_BigInteger1(baseName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, minimum: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, maximum: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_GeneralName2(baseName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>) = ".ctor";
            inst fn _ctor_GeneralName_BigInteger_BigInteger1(baseName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, minimum: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, maximum: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn get_Base() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>;
            inst fn get_Maximum() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Minimum() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
