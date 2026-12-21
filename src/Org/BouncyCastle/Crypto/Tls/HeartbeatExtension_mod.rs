use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+HeartbeatExtension")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "HeartbeatExtension", feature = "Org+BouncyCastle+Crypto+Tls+HeartbeatExtension")]
    class HeartbeatExtension: __il::Il2CppObject {
        fields {
            pub mMode: u8,
        }
        methods {
            virtual(5) fn Encode(output: __il::Gc<crate::System::IO::Stream>);
            ctor fn New(mode: u8);
            static fn Parse(input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::HeartbeatExtension>;
            inst fn _ctor(mode: u8) = ".ctor";
            virtual(4) fn get_Mode() -> u8;
        }
    }
}
