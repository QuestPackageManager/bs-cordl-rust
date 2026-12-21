use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Operators+CmsKeyTransRecipientInfoGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Operators", "CmsKeyTransRecipientInfoGenerator", feature = "Org+BouncyCastle+Operators+CmsKeyTransRecipientInfoGenerator")]
    class CmsKeyTransRecipientInfoGenerator: crate::Org::BouncyCastle::Cms::KeyTransRecipientInfoGenerator {
        fields {
            pub keyWrapper: __il::Gc<crate::Org::BouncyCastle::Crypto::IKeyWrapper>,
        }
        methods {
            virtual(6) fn GenerateWrappedKey(contentKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Il2CppArray1(subjectKeyID: __il::Gc<__il::Il2CppArray<u8>>, keyWrapper: __il::Gc<crate::Org::BouncyCastle::Crypto::IKeyWrapper>);
            ctor fn New_X509Certificate0(recipCert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, keyWrapper: __il::Gc<crate::Org::BouncyCastle::Crypto::IKeyWrapper>);
            inst fn _ctor_Il2CppArray1(subjectKeyID: __il::Gc<__il::Il2CppArray<u8>>, keyWrapper: __il::Gc<crate::Org::BouncyCastle::Crypto::IKeyWrapper>) = ".ctor";
            inst fn _ctor_X509Certificate0(recipCert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, keyWrapper: __il::Gc<crate::Org::BouncyCastle::Crypto::IKeyWrapper>) = ".ctor";
            virtual(5) fn get_AlgorithmDetails() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
        }
    }
}
