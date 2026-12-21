use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Oiw+ElGamalParameter")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Oiw", "ElGamalParameter", feature = "Org+BouncyCastle+Asn1+Oiw+ElGamalParameter")]
    class ElGamalParameter: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub p: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub g: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
        }
        methods {
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_BigInteger_BigInteger0(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_BigInteger_BigInteger0(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn get_G() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_P() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
