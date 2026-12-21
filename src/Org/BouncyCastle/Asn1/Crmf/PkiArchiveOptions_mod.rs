use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Crmf+PkiArchiveOptions")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Crmf", "PkiArchiveOptions", feature = "Org+BouncyCastle+Asn1+Crmf+PkiArchiveOptions")]
    class PkiArchiveOptions: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
        }
        consts {
            archiveRemGenPrivKey: i32 = 2i32;
            encryptedPrivKey: i32 = 0i32;
            keyGenParameters: i32 = 1i32;
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PkiArchiveOptions>;
            ctor fn New_Asn1OctetString2(keyGenParameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            ctor fn New_Asn1TaggedObject0(tagged: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>);
            ctor fn New_EncryptedKey1(encKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::EncryptedKey>);
            ctor fn New__cordl_bool3(archiveRemGenPrivKey: bool);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1OctetString2(keyGenParameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            inst fn _ctor_Asn1TaggedObject0(tagged: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>) = ".ctor";
            inst fn _ctor_EncryptedKey1(encKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::EncryptedKey>) = ".ctor";
            inst fn _ctor__cordl_bool3(archiveRemGenPrivKey: bool) = ".ctor";
            virtual(6) fn get_Type() -> i32;
            virtual(7) fn get_Value() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
        }
    }
}
