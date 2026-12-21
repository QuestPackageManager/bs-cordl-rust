use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IO+SignerSink")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.IO", "SignerSink", feature = "Org+BouncyCastle+Crypto+IO+SignerSink")]
    class SignerSink: crate::Org::BouncyCastle::Utilities::IO::BaseOutputStream {
        fields {
            pub mSigner: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>,
        }
        methods {
            ctor fn New(signer: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>);
            virtual(38) fn Write(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            virtual(40) fn WriteByte(b: u8);
            inst fn _ctor(signer: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>) = ".ctor";
            virtual(43) fn get_Signer() -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>;
        }
    }
}
