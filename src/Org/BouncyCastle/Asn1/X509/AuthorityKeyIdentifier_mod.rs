use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+AuthorityKeyIdentifier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "AuthorityKeyIdentifier", feature = "Org+BouncyCastle+Asn1+X509+AuthorityKeyIdentifier")]
    class AuthorityKeyIdentifier: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub keyidentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub certissuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>,
            pub certserno: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
        }
        methods {
            static fn FromExtensions(extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AuthorityKeyIdentifier>;
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AuthorityKeyIdentifier> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AuthorityKeyIdentifier> = "GetInstance";
            inst fn GetKeyIdentifier() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_GeneralNames_BigInteger3(name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>, serialNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_Il2CppArray4(keyIdentifier: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppArray_GeneralNames_BigInteger5(keyIdentifier: __il::Gc<__il::Il2CppArray<u8>>, name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>, serialNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_SubjectPublicKeyInfo1(spki: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>);
            ctor fn New_SubjectPublicKeyInfo_GeneralNames_BigInteger2(spki: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>, name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>, serialNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_GeneralNames_BigInteger3(name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>, serialNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_Il2CppArray4(keyIdentifier: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppArray_GeneralNames_BigInteger5(keyIdentifier: __il::Gc<__il::Il2CppArray<u8>>, name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>, serialNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_SubjectPublicKeyInfo1(spki: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>) = ".ctor";
            inst fn _ctor_SubjectPublicKeyInfo_GeneralNames_BigInteger2(spki: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>, name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>, serialNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn get_AuthorityCertIssuer() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>;
            inst fn get_AuthorityCertSerialNumber() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
