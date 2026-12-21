use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+PkiBody")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "PkiBody", feature = "Org+BouncyCastle+Asn1+Cmp+PkiBody")]
    class PkiBody: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub tagNo: i32,
            pub body: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
        }
        consts {
            TYPE_CA_KEY_UPDATE_ANN: i32 = 15i32;
            TYPE_CERT_ANN: i32 = 16i32;
            TYPE_CERT_CONFIRM: i32 = 24i32;
            TYPE_CERT_REP: i32 = 3i32;
            TYPE_CERT_REQ: i32 = 2i32;
            TYPE_CONFIRM: i32 = 19i32;
            TYPE_CRL_ANN: i32 = 18i32;
            TYPE_CROSS_CERT_REP: i32 = 14i32;
            TYPE_CROSS_CERT_REQ: i32 = 13i32;
            TYPE_ERROR: i32 = 23i32;
            TYPE_GEN_MSG: i32 = 21i32;
            TYPE_GEN_REP: i32 = 22i32;
            TYPE_INIT_REP: i32 = 1i32;
            TYPE_INIT_REQ: i32 = 0i32;
            TYPE_KEY_RECOVERY_REP: i32 = 10i32;
            TYPE_KEY_RECOVERY_REQ: i32 = 9i32;
            TYPE_KEY_UPDATE_REP: i32 = 8i32;
            TYPE_KEY_UPDATE_REQ: i32 = 7i32;
            TYPE_NESTED: i32 = 20i32;
            TYPE_P10_CERT_REQ: i32 = 4i32;
            TYPE_POLL_REP: i32 = 26i32;
            TYPE_POLL_REQ: i32 = 25i32;
            TYPE_POPO_CHALL: i32 = 5i32;
            TYPE_POPO_REP: i32 = 6i32;
            TYPE_REVOCATION_ANN: i32 = 17i32;
            TYPE_REVOCATION_REP: i32 = 12i32;
            TYPE_REVOCATION_REQ: i32 = 11i32;
        }
        methods {
            static fn GetBodyForType(_cordl_type: i32, o: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiBody>;
            ctor fn New_Asn1TaggedObject0(tagged: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>);
            ctor fn New_i32_Asn1Encodable1(_cordl_type: i32, content: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1TaggedObject0(tagged: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>) = ".ctor";
            inst fn _ctor_i32_Asn1Encodable1(_cordl_type: i32, content: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            virtual(7) fn get_Content() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
            virtual(6) fn get_Type() -> i32;
        }
    }
}
