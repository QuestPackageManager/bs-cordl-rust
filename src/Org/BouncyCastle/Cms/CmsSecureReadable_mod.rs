use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsSecureReadable")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsSecureReadable", feature = "Org+BouncyCastle+Cms+CmsSecureReadable")]
    interface CmsSecureReadable, contract = CmsSecureReadable_Methods {
        methods {
            virtual(2) fn GetReadable(key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsReadable>;
            virtual(0) fn get_Algorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            virtual(1) fn get_CryptoObject() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
