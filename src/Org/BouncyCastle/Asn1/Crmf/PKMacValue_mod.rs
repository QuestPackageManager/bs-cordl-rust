use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Crmf+PKMacValue")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Crmf", "PKMacValue", feature = "Org+BouncyCastle+Asn1+Crmf+PKMacValue")]
    class PKMacValue: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub algID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub macValue: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PKMacValue> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PKMacValue> = "GetInstance";
            ctor fn New_AlgorithmIdentifier_DerBitString2(algID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, macValue: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>);
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_PbmParameter_DerBitString1(pbmParams: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PbmParameter>, macValue: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_AlgorithmIdentifier_DerBitString2(algID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, macValue: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>) = ".ctor";
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_PbmParameter_DerBitString1(pbmParams: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PbmParameter>, macValue: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>) = ".ctor";
            virtual(6) fn get_AlgID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            virtual(7) fn get_MacValue() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
        }
    }
}
