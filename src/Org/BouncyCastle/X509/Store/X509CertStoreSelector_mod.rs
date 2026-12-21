use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+Store+X509CertStoreSelector")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509.Store", "X509CertStoreSelector", feature = "Org+BouncyCastle+X509+Store+X509CertStoreSelector")]
    class X509CertStoreSelector: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::X509::Store::IX509Selector,
            crate::System::ICloneable,
        }
        fields {
            pub authorityKeyIdentifier: __il::Gc<__il::Il2CppArray<u8>>,
            pub basicConstraints: i32,
            pub certificate: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>,
            pub certificateValid: __il::Gc<crate::Org::BouncyCastle::Utilities::Date::DateTimeObject>,
            pub extendedKeyUsage: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
            pub ignoreX509NameOrdering: bool,
            pub issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>,
            pub keyUsage: __il::Gc<__il::Il2CppArray<bool>>,
            pub policy: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
            pub privateKeyValid: __il::Gc<crate::Org::BouncyCastle::Utilities::Date::DateTimeObject>,
            pub serialNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>,
            pub subjectKeyIdentifier: __il::Gc<__il::Il2CppArray<u8>>,
            pub subjectPublicKey: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>,
            pub subjectPublicKeyAlgID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
        }
        methods {
            virtual(6) fn Clone() -> __il::Gc<__il::Il2CppObject>;
            static fn CopyBoolArray(b: __il::Gc<__il::Il2CppArray<bool>>) -> __il::Gc<__il::Il2CppArray<bool>>;
            static fn CopySet(s: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            static fn GetSubjectPublicKey(c: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>;
            static fn IssuersMatch(a: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, b: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>) -> bool;
            virtual(7) fn Match(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn MatchExtension(b: __il::Gc<__il::Il2CppArray<u8>>, c: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> bool;
            ctor fn New_0();
            ctor fn New_X509CertStoreSelector1(o: __il::Gc<crate::Org::BouncyCastle::X509::Store::X509CertStoreSelector>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_X509CertStoreSelector1(o: __il::Gc<crate::Org::BouncyCastle::X509::Store::X509CertStoreSelector>) = ".ctor";
            inst fn get_AuthorityKeyIdentifier() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_BasicConstraints() -> i32;
            inst fn get_Certificate() -> __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>;
            inst fn get_CertificateValid() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Date::DateTimeObject>;
            inst fn get_ExtendedKeyUsage() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            inst fn get_IgnoreX509NameOrdering() -> bool;
            inst fn get_Issuer() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
            inst fn get_IssuerAsString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_KeyUsage() -> __il::Gc<__il::Il2CppArray<bool>>;
            inst fn get_Policy() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            inst fn get_PrivateKeyValid() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Date::DateTimeObject>;
            inst fn get_SerialNumber() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Subject() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
            inst fn get_SubjectAsString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SubjectKeyIdentifier() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_SubjectPublicKey() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>;
            inst fn get_SubjectPublicKeyAlgID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn set_AuthorityKeyIdentifier(value: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn set_BasicConstraints(value: i32);
            inst fn set_Certificate(value: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>);
            inst fn set_CertificateValid(value: __il::Gc<crate::Org::BouncyCastle::Utilities::Date::DateTimeObject>);
            inst fn set_ExtendedKeyUsage(value: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>);
            inst fn set_IgnoreX509NameOrdering(value: bool);
            inst fn set_Issuer(value: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>);
            inst fn set_KeyUsage(value: __il::Gc<__il::Il2CppArray<bool>>);
            inst fn set_Policy(value: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>);
            inst fn set_PrivateKeyValid(value: __il::Gc<crate::Org::BouncyCastle::Utilities::Date::DateTimeObject>);
            inst fn set_SerialNumber(value: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            inst fn set_Subject(value: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>);
            inst fn set_SubjectKeyIdentifier(value: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn set_SubjectPublicKey(value: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>);
            inst fn set_SubjectPublicKeyAlgID(value: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
        }
    }
}
