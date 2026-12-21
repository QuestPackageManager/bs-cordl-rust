use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Operators+Asn1KeyWrapper")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Operators", "Asn1KeyWrapper", feature = "Org+BouncyCastle+Crypto+Operators+Asn1KeyWrapper")]
    class Asn1KeyWrapper: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IKeyWrapper,
        }
        fields {
            pub algorithm: __il::Gc<__il::Il2CppString>,
            pub wrapper: __il::Gc<crate::Org::BouncyCastle::Crypto::IKeyWrapper>,
        }
        methods {
            ctor fn New(algorithm: __il::Gc<__il::Il2CppString>, cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>);
            inst fn Wrap(keyData: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockResult>;
            inst fn _ctor(algorithm: __il::Gc<__il::Il2CppString>, cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) = ".ctor";
            inst fn get_AlgorithmDetails() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
