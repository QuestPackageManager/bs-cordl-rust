use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Crmf+ProofOfPossession")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Crmf", "ProofOfPossession", feature = "Org+BouncyCastle+Asn1+Crmf+ProofOfPossession")]
    class ProofOfPossession: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub tagNo: i32,
            pub obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
        }
        consts {
            TYPE_KEY_AGREEMENT: i32 = 3i32;
            TYPE_KEY_ENCIPHERMENT: i32 = 2i32;
            TYPE_RA_VERIFIED: i32 = 0i32;
            TYPE_SIGNING_KEY: i32 = 1i32;
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::ProofOfPossession>;
            ctor fn New_1();
            ctor fn New_Asn1TaggedObject0(tagged: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>);
            ctor fn New_PopoSigningKey2(Poposk: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PopoSigningKey>);
            ctor fn New_i32_PopoPrivKey3(_cordl_type: i32, privkey: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PopoPrivKey>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_Asn1TaggedObject0(tagged: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>) = ".ctor";
            inst fn _ctor_PopoSigningKey2(Poposk: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PopoSigningKey>) = ".ctor";
            inst fn _ctor_i32_PopoPrivKey3(_cordl_type: i32, privkey: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PopoPrivKey>) = ".ctor";
            virtual(7) fn get_Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
            virtual(6) fn get_Type() -> i32;
        }
    }
}
