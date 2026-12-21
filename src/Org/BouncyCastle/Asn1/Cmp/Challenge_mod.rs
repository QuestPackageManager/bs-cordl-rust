use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+Challenge")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "Challenge", feature = "Org+BouncyCastle+Asn1+Cmp+Challenge")]
    class Challenge: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub owf: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub witness: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub challenge: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::Challenge>;
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            virtual(6) fn get_Owf() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
        }
    }
}
