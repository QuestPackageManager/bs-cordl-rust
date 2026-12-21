use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+HeartbeatMessage")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "HeartbeatMessage", feature = "Org+BouncyCastle+Crypto+Tls+HeartbeatMessage")]
    class HeartbeatMessage: __il::Il2CppObject {
        fields {
            pub mType: u8,
            pub mPayload: __il::Gc<__il::Il2CppArray<u8>>,
            pub mPaddingLength: i32,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Crypto+Tls+HeartbeatMessage+PayloadBuffer")]
            pub PayloadBuffer = crate::Org::BouncyCastle::Crypto::Tls::HeartbeatMessage_PayloadBuffer;
        }
        methods {
            virtual(4) fn Encode(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, output: __il::Gc<crate::System::IO::Stream>);
            ctor fn New(_cordl_type: u8, payload: __il::Gc<__il::Il2CppArray<u8>>, paddingLength: i32);
            static fn Parse(input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::HeartbeatMessage>;
            inst fn _ctor(_cordl_type: u8, payload: __il::Gc<__il::Il2CppArray<u8>>, paddingLength: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+HeartbeatMessage+PayloadBuffer")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "HeartbeatMessage/PayloadBuffer", feature = "Org+BouncyCastle+Crypto+Tls+HeartbeatMessage+PayloadBuffer")]
    class HeartbeatMessage_PayloadBuffer: crate::System::IO::MemoryStream {
        methods {
            ctor fn New();
            inst fn ToTruncatedByteArray(payloadLength: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor() = ".ctor";
        }
    }
}
