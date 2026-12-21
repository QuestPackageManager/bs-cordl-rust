use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+OidGroup")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "OidGroup")]
    enum OidGroup: i32 {
        All = 0i32,
        Attribute = 5i32,
        EncryptionAlgorithm = 2i32,
        EnhancedKeyUsage = 7i32,
        ExtensionOrAttribute = 6i32,
        HashAlgorithm = 1i32,
        KeyDerivationFunction = 10i32,
        Policy = 8i32,
        PublicKeyAlgorithm = 3i32,
        SignatureAlgorithm = 4i32,
        Template = 9i32,
    }
}
