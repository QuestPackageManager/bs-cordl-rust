use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+SubjectKeyIdentifier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "SubjectKeyIdentifier", feature = "Org+BouncyCastle+Asn1+X509+SubjectKeyIdentifier")]
    class SubjectKeyIdentifier: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub keyIdentifier: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            static fn CreateSha1KeyIdentifier(keyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectKeyIdentifier>;
            static fn CreateTruncatedSha1KeyIdentifier(keyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectKeyIdentifier>;
            static fn FromExtensions(extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectKeyIdentifier>;
            static fn GetDigest(spki: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectKeyIdentifier> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectKeyIdentifier> = "GetInstance";
            inst fn GetKeyIdentifier() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Asn1OctetString1(keyID: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            ctor fn New_Il2CppArray0(keyID: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_SubjectPublicKeyInfo2(spki: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1OctetString1(keyID: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            inst fn _ctor_Il2CppArray0(keyID: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_SubjectPublicKeyInfo2(spki: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>) = ".ctor";
        }
    }
}
