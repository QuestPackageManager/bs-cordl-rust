use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Crmf+EncKeyWithID")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Crmf", "EncKeyWithID", feature = "Org+BouncyCastle+Asn1+Crmf+EncKeyWithID")]
    class EncKeyWithID: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub privKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo>,
            pub identifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::EncKeyWithID>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_PrivateKeyInfo1(privKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo>);
            ctor fn New_PrivateKeyInfo_DerUtf8String2(privKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo>, str: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtf8String>);
            ctor fn New_PrivateKeyInfo_GeneralName3(privKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo>, generalName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_PrivateKeyInfo1(privKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo>) = ".ctor";
            inst fn _ctor_PrivateKeyInfo_DerUtf8String2(privKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo>, str: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtf8String>) = ".ctor";
            inst fn _ctor_PrivateKeyInfo_GeneralName3(privKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo>, generalName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>) = ".ctor";
            virtual(7) fn get_HasIdentifier() -> bool;
            virtual(9) fn get_Identifier() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
            virtual(8) fn get_IsIdentifierUtf8String() -> bool;
            virtual(6) fn get_PrivateKey() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo>;
        }
    }
}
