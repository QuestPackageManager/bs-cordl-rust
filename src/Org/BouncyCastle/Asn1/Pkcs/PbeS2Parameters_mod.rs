use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Pkcs+PbeS2Parameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Pkcs", "PbeS2Parameters", feature = "Org+BouncyCastle+Asn1+Pkcs+PbeS2Parameters")]
    class PbeS2Parameters: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub func: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::KeyDerivationFunc>,
            pub scheme: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::EncryptionScheme>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PbeS2Parameters>;
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_KeyDerivationFunc_EncryptionScheme0(keyDevFunc: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::KeyDerivationFunc>, encScheme: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::EncryptionScheme>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_KeyDerivationFunc_EncryptionScheme0(keyDevFunc: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::KeyDerivationFunc>, encScheme: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::EncryptionScheme>) = ".ctor";
            inst fn get_EncryptionScheme() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::EncryptionScheme>;
            inst fn get_KeyDerivationFunc() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::KeyDerivationFunc>;
        }
    }
}
