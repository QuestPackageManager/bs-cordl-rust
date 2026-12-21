use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Security+WrapperUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Security", "WrapperUtilities", feature = "Org+BouncyCastle+Security+WrapperUtilities")]
    class WrapperUtilities: __il::Il2CppObject {
        types {
            #[cfg(feature = "Org+BouncyCastle+Security+WrapperUtilities+BufferedCipherWrapper")]
            pub BufferedCipherWrapper = crate::Org::BouncyCastle::Security::WrapperUtilities_BufferedCipherWrapper;
            #[cfg(feature = "Org+BouncyCastle+Security+WrapperUtilities+WrapAlgorithm")]
            pub WrapAlgorithm = crate::Org::BouncyCastle::Security::WrapperUtilities_WrapAlgorithm;
        }
        methods {
            static fn GetAlgorithmName(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<__il::Il2CppString>;
            static fn GetWrapper_DerObjectIdentifier0(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IWrapper> = "GetWrapper";
            static fn GetWrapper_Il2CppString1(algorithm: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IWrapper> = "GetWrapper";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Security+WrapperUtilities+BufferedCipherWrapper")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Security", "WrapperUtilities/BufferedCipherWrapper", feature = "Org+BouncyCastle+Security+WrapperUtilities+BufferedCipherWrapper")]
    class WrapperUtilities_BufferedCipherWrapper: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IWrapper,
        }
        fields {
            pub cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBufferedCipher>,
            pub forWrapping: bool,
        }
        methods {
            inst fn Init(forWrapping: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBufferedCipher>);
            inst fn Unwrap(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn Wrap(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBufferedCipher>) = ".ctor";
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Security+WrapperUtilities+WrapAlgorithm")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Security", "WrapperUtilities/WrapAlgorithm")]
    enum WrapperUtilities_WrapAlgorithm: i32 {
        AESRFC3211WRAP = 6i32,
        AESWRAP = 0i32,
        CAMELLIARFC3211WRAP = 7i32,
        CAMELLIAWRAP = 1i32,
        DESEDERFC3211WRAP = 5i32,
        DESEDEWRAP = 2i32,
        RC2WRAP = 3i32,
        SEEDWRAP = 4i32,
    }
}
