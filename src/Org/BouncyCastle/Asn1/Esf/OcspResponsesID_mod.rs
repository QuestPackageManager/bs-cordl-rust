use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Esf+OcspResponsesID")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Esf", "OcspResponsesID", feature = "Org+BouncyCastle+Asn1+Esf+OcspResponsesID")]
    class OcspResponsesID: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub ocspIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OcspIdentifier>,
            pub ocspRepHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHash>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OcspResponsesID>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_OcspIdentifier1(ocspIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OcspIdentifier>);
            ctor fn New_OcspIdentifier_OtherHash2(ocspIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OcspIdentifier>, ocspRepHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHash>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_OcspIdentifier1(ocspIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OcspIdentifier>) = ".ctor";
            inst fn _ctor_OcspIdentifier_OtherHash2(ocspIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OcspIdentifier>, ocspRepHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHash>) = ".ctor";
            inst fn get_OcspIdentifier() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OcspIdentifier>;
            inst fn get_OcspRepHash() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHash>;
        }
    }
}
