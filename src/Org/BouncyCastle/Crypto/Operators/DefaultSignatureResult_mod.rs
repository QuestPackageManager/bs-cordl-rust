use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Operators+DefaultSignatureResult")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Operators", "DefaultSignatureResult", feature = "Org+BouncyCastle+Crypto+Operators+DefaultSignatureResult")]
    class DefaultSignatureResult: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IBlockResult,
        }
        fields {
            pub mSigner: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>,
        }
        methods {
            inst fn Collect_0() -> __il::Gc<__il::Il2CppArray<u8>> = "Collect";
            inst fn Collect_Il2CppArray_i32_1(sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32) -> i32 = "Collect";
            ctor fn New(signer: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>);
            inst fn _ctor(signer: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>) = ".ctor";
        }
    }
}
