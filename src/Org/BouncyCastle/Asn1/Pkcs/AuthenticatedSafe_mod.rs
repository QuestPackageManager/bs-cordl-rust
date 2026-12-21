use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Pkcs+AuthenticatedSafe")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Pkcs", "AuthenticatedSafe", feature = "Org+BouncyCastle+Asn1+Pkcs+AuthenticatedSafe")]
    class AuthenticatedSafe: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub info: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::ContentInfo>>>,
            pub isBer: bool,
        }
        methods {
            static fn Copy(info: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::ContentInfo>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::ContentInfo>>>;
            inst fn GetContentInfo() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::ContentInfo>>>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::AuthenticatedSafe>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Il2CppArray1(info: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::ContentInfo>>>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Il2CppArray1(info: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::ContentInfo>>>) = ".ctor";
        }
    }
}
