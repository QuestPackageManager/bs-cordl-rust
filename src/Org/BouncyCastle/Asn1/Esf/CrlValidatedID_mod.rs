use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Esf+CrlValidatedID")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Esf", "CrlValidatedID", feature = "Org+BouncyCastle+Asn1+Esf+CrlValidatedID")]
    class CrlValidatedID: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub crlHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHash>,
            pub crlIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::CrlIdentifier>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::CrlValidatedID>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_OtherHash1(crlHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHash>);
            ctor fn New_OtherHash_CrlIdentifier2(crlHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHash>, crlIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::CrlIdentifier>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_OtherHash1(crlHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHash>) = ".ctor";
            inst fn _ctor_OtherHash_CrlIdentifier2(crlHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHash>, crlIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::CrlIdentifier>) = ".ctor";
            inst fn get_CrlHash() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHash>;
            inst fn get_CrlIdentifier() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::CrlIdentifier>;
        }
    }
}
