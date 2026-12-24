use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+CryptoPro+CryptoProObjectIdentifiers")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.CryptoPro", "CryptoProObjectIdentifiers", feature = "Org+BouncyCastle+Asn1+CryptoPro+CryptoProObjectIdentifiers")]
    class CryptoProObjectIdentifiers: __il::Il2CppObject, contract = CryptoProObjectIdentifiers_Methods {
        consts {
            GostID: &'static str = "1.2.643.2.2";
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
