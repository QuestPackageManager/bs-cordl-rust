use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Operators+CmsContentEncryptorBuilder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Operators", "CmsContentEncryptorBuilder", feature = "Org+BouncyCastle+Operators+CmsContentEncryptorBuilder")]
    class CmsContentEncryptorBuilder: __il::Il2CppObject {
        fields {
            pub encryptionOID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub keySize: i32,
            pub helper: __il::Gc<crate::Org::BouncyCastle::Cms::EnvelopedDataHelper>,
        }
        methods {
            inst fn Build() -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherBuilderWithKey>;
            static fn GetKeySize(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> i32;
            ctor fn New_DerObjectIdentifier0(encryptionOID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            ctor fn New_i32_1(encryptionOID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, keySize: i32);
            inst fn _ctor_DerObjectIdentifier0(encryptionOID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn _ctor_i32_1(encryptionOID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, keySize: i32) = ".ctor";
        }
    }
}
