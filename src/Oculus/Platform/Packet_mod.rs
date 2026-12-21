use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Packet")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Packet", feature = "Oculus+Platform+Packet")]
    class Packet: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _cordl_size: u64,
            pub packetHandle: crate::System::IntPtr,
        }
        methods {
            inst fn Dispose();
            virtual(1) fn Finalize();
            ctor fn New(packetHandle: crate::System::IntPtr);
            inst fn ReadBytes(destination: __il::Gc<__il::Il2CppArray<u8>>) -> u64;
            inst fn _ctor(packetHandle: crate::System::IntPtr) = ".ctor";
            inst fn get_SenderID() -> u64;
            inst fn get_Size() -> u64;
        }
    }
}
