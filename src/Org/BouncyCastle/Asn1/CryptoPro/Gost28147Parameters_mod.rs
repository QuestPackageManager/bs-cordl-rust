use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+CryptoPro+Gost28147Parameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.CryptoPro", "Gost28147Parameters", feature = "Org+BouncyCastle+Asn1+CryptoPro+Gost28147Parameters")]
    class Gost28147Parameters: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub iv: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub paramSet: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::CryptoPro::Gost28147Parameters> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::CryptoPro::Gost28147Parameters> = "GetInstance";
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
        }
    }
}
