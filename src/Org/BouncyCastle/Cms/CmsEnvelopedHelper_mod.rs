use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsEnvelopedHelper")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsEnvelopedHelper", feature = "Org+BouncyCastle+Cms+CmsEnvelopedHelper")]
    class CmsEnvelopedHelper: __il::Il2CppObject {
        types {
            #[cfg(feature = "Org+BouncyCastle+Cms+CmsEnvelopedHelper+CmsAuthenticatedSecureReadable")]
            pub CmsAuthenticatedSecureReadable = crate::Org::BouncyCastle::Cms::CmsEnvelopedHelper_CmsAuthenticatedSecureReadable;
            #[cfg(feature = "Org+BouncyCastle+Cms+CmsEnvelopedHelper+CmsEnvelopedSecureReadable")]
            pub CmsEnvelopedSecureReadable = crate::Org::BouncyCastle::Cms::CmsEnvelopedHelper_CmsEnvelopedSecureReadable;
        }
        methods {
            static fn BuildRecipientInformationStore(recipientInfos: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, secureReadable: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSecureReadable>) -> __il::Gc<crate::Org::BouncyCastle::Cms::RecipientInformationStore>;
            inst fn CreateAsymmetricCipher(encryptionOid: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBufferedCipher>;
            inst fn CreateWrapper(encryptionOid: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IWrapper>;
            inst fn GetAsymmetricEncryptionAlgName(encryptionAlgOid: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetKeySize(oid: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn GetRfc3211WrapperName(oid: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            static fn ReadRecipientInfo(infos: __il::Gc<crate::System::Collections::IList>, info: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::RecipientInfo>, secureReadable: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSecureReadable>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Cms+CmsEnvelopedHelper+CmsAuthenticatedSecureReadable"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsEnvelopedHelper/CmsAuthenticatedSecureReadable", feature = "Org+BouncyCastle+Cms+CmsEnvelopedHelper+CmsAuthenticatedSecureReadable")]
    class CmsEnvelopedHelper_CmsAuthenticatedSecureReadable: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Cms::CmsSecureReadable,
        }
        fields {
            pub algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>,
            pub readable: __il::Gc<crate::Org::BouncyCastle::Cms::CmsReadable>,
        }
        methods {
            inst fn GetReadable(sKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsReadable>;
            ctor fn New(algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, readable: __il::Gc<crate::Org::BouncyCastle::Cms::CmsReadable>);
            inst fn _ctor(algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, readable: __il::Gc<crate::Org::BouncyCastle::Cms::CmsReadable>) = ".ctor";
            inst fn get_Algorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_CryptoObject() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsEnvelopedHelper+CmsEnvelopedSecureReadable")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsEnvelopedHelper/CmsEnvelopedSecureReadable", feature = "Org+BouncyCastle+Cms+CmsEnvelopedHelper+CmsEnvelopedSecureReadable")]
    class CmsEnvelopedHelper_CmsEnvelopedSecureReadable: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Cms::CmsSecureReadable,
        }
        fields {
            pub algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBufferedCipher>,
            pub readable: __il::Gc<crate::Org::BouncyCastle::Cms::CmsReadable>,
        }
        methods {
            inst fn GetReadable(sKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsReadable>;
            ctor fn New(algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, readable: __il::Gc<crate::Org::BouncyCastle::Cms::CmsReadable>);
            inst fn _ctor(algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, readable: __il::Gc<crate::Org::BouncyCastle::Cms::CmsReadable>) = ".ctor";
            inst fn get_Algorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_CryptoObject() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
