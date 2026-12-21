use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ENet+Library")]
cordl_type! {
    #[il2cpp("ENet", "Library", feature = "ENet+Library")]
    class Library: __il::Il2CppObject {
        consts {
            maxChannelCount: u32 = 255u32;
            maxPacketSize: u32 = 33554432u32;
            maxPeers: u32 = 4095u32;
            throttleAcceleration: u32 = 2u32;
            throttleDeceleration: u32 = 2u32;
            throttleInterval: u32 = 5000u32;
            throttleScale: u32 = 32u32;
            throttleThreshold: u32 = 40u32;
            timeoutLimit: u32 = 32u32;
            timeoutMaximum: u32 = 30000u32;
            timeoutMinimum: u32 = 5000u32;
            version: u32 = 132103u32;
        }
        methods {
            static fn CRC64(buffers: crate::System::IntPtr, bufferCount: i32) -> u64;
            static fn Deinitialize();
            static fn InitOpenSSL();
            static fn Initialize_0() -> bool = "Initialize";
            static fn Initialize_Callbacks1(callbacks: __il::Gc<crate::ENet::Callbacks>) -> bool = "Initialize";
            static fn get_Time() -> u32;
        }
    }
}
