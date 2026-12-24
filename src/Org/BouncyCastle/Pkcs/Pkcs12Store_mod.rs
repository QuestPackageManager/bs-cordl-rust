use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkcs+Pkcs12Store")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkcs", "Pkcs12Store", feature = "Org+BouncyCastle+Pkcs+Pkcs12Store")]
    class Pkcs12Store: __il::Il2CppObject {
        fields {
            pub keys: __il::Gc<crate::Org::BouncyCastle::Pkcs::Pkcs12Store_IgnoresCaseHashtable>,
            pub localIds: __il::Gc<crate::System::Collections::IDictionary>,
            pub certs: __il::Gc<crate::Org::BouncyCastle::Pkcs::Pkcs12Store_IgnoresCaseHashtable>,
            pub chainCerts: __il::Gc<crate::System::Collections::IDictionary>,
            pub keyCerts: __il::Gc<crate::System::Collections::IDictionary>,
            pub keyAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub keyPrfAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub certAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub certPrfAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub useDerEncoding: bool,
            pub unmarkedKeyEntry: __il::Gc<crate::Org::BouncyCastle::Pkcs::AsymmetricKeyEntry>,
        }
        consts {
            IgnoreUselessPasswordProperty: &'static str = "Org.BouncyCastle.Pkcs12.IgnoreUselessPassword";
            MinIterations: i32 = 1024i32;
            SaltSize: i32 = 20i32;
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Pkcs+Pkcs12Store+CertId")]
            pub CertId = crate::Org::BouncyCastle::Pkcs::Pkcs12Store_CertId;
            #[cfg(feature = "Org+BouncyCastle+Pkcs+Pkcs12Store+IgnoresCaseHashtable")]
            pub IgnoresCaseHashtable = crate::Org::BouncyCastle::Pkcs::Pkcs12Store_IgnoresCaseHashtable;
        }
        methods {
            static fn CalculatePbeMac(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, salt: __il::Gc<__il::Il2CppArray<u8>>, itCount: i32, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, wrongPkcs12Zero: bool, data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn ContainsAlias(alias: __il::Gc<__il::Il2CppString>) -> bool;
            static fn CreateSubjectKeyID(pubKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectKeyIdentifier>;
            static fn CryptPbeData(forEncryption: bool, algId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, wrongPkcs12Zero: bool, data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn DeleteEntry(alias: __il::Gc<__il::Il2CppString>);
            inst fn GetAliasesTable() -> __il::Gc<crate::System::Collections::IDictionary>;
            inst fn GetCertificate(alias: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Pkcs::X509CertificateEntry>;
            inst fn GetCertificateAlias(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetCertificateChain(alias: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Pkcs::X509CertificateEntry>>>;
            inst fn GetKey(alias: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Pkcs::AsymmetricKeyEntry>;
            inst fn IsCertificateEntry(alias: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn IsEntryOfType(alias: __il::Gc<__il::Il2CppString>, entryType: __il::Gc<crate::System::Type>) -> bool;
            inst fn IsKeyEntry(alias: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn Load(input: __il::Gc<crate::System::IO::Stream>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>);
            virtual(4) fn LoadKeyBag(privKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo>, bagAttributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>);
            virtual(5) fn LoadPkcs8ShroudedKeyBag(encPrivKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::EncryptedPrivateKeyInfo>, bagAttributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, wrongPkcs12Zero: bool);
            ctor fn New_2();
            ctor fn New_DerObjectIdentifier_DerObjectIdentifier_DerObjectIdentifier_DerObjectIdentifier__cordl_bool1(keyAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, keyPrfAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, certAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, certPrfAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, useDerEncoding: bool);
            ctor fn New_DerObjectIdentifier_DerObjectIdentifier__cordl_bool0(keyAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, certAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, useDerEncoding: bool);
            ctor fn New_Stream_Il2CppArray3(input: __il::Gc<crate::System::IO::Stream>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>);
            inst fn Save(stream: __il::Gc<crate::System::IO::Stream>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            inst fn SetCertificateEntry(alias: __il::Gc<__il::Il2CppString>, certEntry: __il::Gc<crate::Org::BouncyCastle::Pkcs::X509CertificateEntry>);
            inst fn SetKeyEntry(alias: __il::Gc<__il::Il2CppString>, keyEntry: __il::Gc<crate::Org::BouncyCastle::Pkcs::AsymmetricKeyEntry>, chain: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Pkcs::X509CertificateEntry>>>);
            inst fn Size() -> i32;
            inst fn _ctor_2() = ".ctor";
            inst fn _ctor_DerObjectIdentifier_DerObjectIdentifier_DerObjectIdentifier_DerObjectIdentifier__cordl_bool1(keyAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, keyPrfAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, certAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, certPrfAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, useDerEncoding: bool) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_DerObjectIdentifier__cordl_bool0(keyAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, certAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, useDerEncoding: bool) = ".ctor";
            inst fn _ctor_Stream_Il2CppArray3(input: __il::Gc<crate::System::IO::Stream>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) = ".ctor";
            inst fn get_Aliases() -> __il::Gc<crate::System::Collections::IEnumerable>;
            inst fn get_Count() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkcs+Pkcs12Store+CertId")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkcs", "Pkcs12Store/CertId", feature = "Org+BouncyCastle+Pkcs+Pkcs12Store+CertId")]
    class Pkcs12Store_CertId: __il::Il2CppObject {
        fields {
            pub id: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_AsymmetricKeyParameter0(pubKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>);
            ctor fn New_Il2CppArray1(id: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor_AsymmetricKeyParameter0(pubKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) = ".ctor";
            inst fn _ctor_Il2CppArray1(id: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_Id() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkcs+Pkcs12Store+IgnoresCaseHashtable")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkcs", "Pkcs12Store/IgnoresCaseHashtable", feature = "Org+BouncyCastle+Pkcs+Pkcs12Store+IgnoresCaseHashtable")]
    class Pkcs12Store_IgnoresCaseHashtable: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub orig: __il::Gc<crate::System::Collections::IDictionary>,
            pub keys: __il::Gc<crate::System::Collections::IDictionary>,
        }
        methods {
            inst fn Clear();
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New();
            inst fn Remove(alias: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor() = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(alias: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Keys() -> __il::Gc<crate::System::Collections::ICollection>;
            inst fn get_Values() -> __il::Gc<crate::System::Collections::ICollection>;
            inst fn set_Item(alias: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
