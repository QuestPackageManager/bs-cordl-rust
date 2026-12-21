use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IO+MacSink")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.IO", "MacSink", feature = "Org+BouncyCastle+Crypto+IO+MacSink")]
    class MacSink: crate::Org::BouncyCastle::Utilities::IO::BaseOutputStream {
        fields {
            pub mMac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>,
        }
        methods {
            ctor fn New(mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>);
            virtual(38) fn Write(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            virtual(40) fn WriteByte(b: u8);
            inst fn _ctor(mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>) = ".ctor";
            virtual(43) fn get_Mac() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>;
        }
    }
}
