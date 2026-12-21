use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Mozilla+PublicKeyAndChallenge")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Mozilla", "PublicKeyAndChallenge", feature = "Org+BouncyCastle+Asn1+Mozilla+PublicKeyAndChallenge")]
    class PublicKeyAndChallenge: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub pkacSeq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
            pub spki: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>,
            pub challenge: __il::Gc<crate::Org::BouncyCastle::Asn1::DerIA5String>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Mozilla::PublicKeyAndChallenge>;
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn get_Challenge() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerIA5String>;
            inst fn get_SubjectPublicKeyInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>;
        }
    }
}
