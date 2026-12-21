use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+Holder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "Holder", feature = "Org+BouncyCastle+Asn1+X509+Holder")]
    class Holder: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub baseCertificateID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>,
            pub entityName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>,
            pub objectDigestInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::ObjectDigestInfo>,
            pub version: i32,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Holder>;
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Asn1TaggedObject0(tagObj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>);
            ctor fn New_GeneralNames4(entityName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>);
            ctor fn New_GeneralNames_i32_5(entityName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>, version: i32);
            ctor fn New_IssuerSerial2(baseCertificateID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>);
            ctor fn New_IssuerSerial_i32_3(baseCertificateID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>, version: i32);
            ctor fn New_ObjectDigestInfo6(objectDigestInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::ObjectDigestInfo>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Asn1TaggedObject0(tagObj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>) = ".ctor";
            inst fn _ctor_GeneralNames4(entityName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>) = ".ctor";
            inst fn _ctor_GeneralNames_i32_5(entityName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>, version: i32) = ".ctor";
            inst fn _ctor_IssuerSerial2(baseCertificateID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>) = ".ctor";
            inst fn _ctor_IssuerSerial_i32_3(baseCertificateID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>, version: i32) = ".ctor";
            inst fn _ctor_ObjectDigestInfo6(objectDigestInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::ObjectDigestInfo>) = ".ctor";
            inst fn get_BaseCertificateID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>;
            inst fn get_EntityName() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>;
            inst fn get_ObjectDigestInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::ObjectDigestInfo>;
            inst fn get_Version() -> i32;
        }
    }
}
