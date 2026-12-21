use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ENet+Packet")]
cordl_type! {
    #[il2cpp("ENet", "Packet", feature = "ENet+Packet")]
    struct Packet {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub nativePacket: crate::System::IntPtr,
        }
        methods {
            inst fn CopyTo(destination: __il::Gc<__il::Il2CppArray<u8>>, startPos: i32);
            inst fn Create_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>) = "Create";
            inst fn Create_Il2CppArray_PacketFlags2(data: __il::Gc<__il::Il2CppArray<u8>>, flags: crate::ENet::PacketFlags) = "Create";
            inst fn Create_Il2CppArray_i32_1(data: __il::Gc<__il::Il2CppArray<u8>>, length: i32) = "Create";
            inst fn Create_Il2CppArray_i32_PacketFlags3(data: __il::Gc<__il::Il2CppArray<u8>>, length: i32, flags: crate::ENet::PacketFlags) = "Create";
            inst fn Create_Il2CppArray_i32_i32_PacketFlags5(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32, flags: crate::ENet::PacketFlags) = "Create";
            inst fn Create_IntPtr_i32_PacketFlags4(data: crate::System::IntPtr, length: i32, flags: crate::ENet::PacketFlags) = "Create";
            inst fn Create_IntPtr_i32_i32_PacketFlags6(data: crate::System::IntPtr, offset: i32, length: i32, flags: crate::ENet::PacketFlags) = "Create";
            inst fn Dispose();
            inst fn SetFreeCallback_IntPtr0(callback: crate::System::IntPtr) = "SetFreeCallback";
            inst fn SetFreeCallback_PacketFreeCallback1(callback: __il::Gc<crate::ENet::PacketFreeCallback>) = "SetFreeCallback";
            inst fn ThrowIfNotCreated();
            inst fn _ctor(packet: crate::System::IntPtr) = ".ctor";
            inst fn get_Data() -> crate::System::IntPtr;
            inst fn get_HasReferences() -> bool;
            inst fn get_IsSet() -> bool;
            inst fn get_Length() -> i32;
            inst fn get_NativeData() -> crate::System::IntPtr;
            inst fn get_UserData() -> crate::System::IntPtr;
            inst fn set_NativeData(value: crate::System::IntPtr);
            inst fn set_UserData(value: crate::System::IntPtr);
        }
    }
}
