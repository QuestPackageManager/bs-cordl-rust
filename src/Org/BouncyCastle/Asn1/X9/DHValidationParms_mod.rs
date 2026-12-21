use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X9+DHValidationParms")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X9", "DHValidationParms", feature = "Org+BouncyCastle+Asn1+X9+DHValidationParms")]
    class DHValidationParms: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub seed: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
            pub pgenCounter: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::DHValidationParms> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::DHValidationParms> = "GetInstance";
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerBitString_DerInteger0(seed: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>, pgenCounter: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerBitString_DerInteger0(seed: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>, pgenCounter: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>) = ".ctor";
            inst fn get_PgenCounter() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            inst fn get_Seed() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
        }
    }
}
