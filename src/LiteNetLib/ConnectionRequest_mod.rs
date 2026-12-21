use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+ConnectionRequest")]
cordl_type! {
    #[il2cpp("LiteNetLib", "ConnectionRequest", feature = "LiteNetLib+ConnectionRequest")]
    class ConnectionRequest: __il::Il2CppObject {
        fields {
            pub _listener: __il::Gc<crate::LiteNetLib::NetManager>,
            pub _used: i32,
            pub Data: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>,
            pub _Result_k__BackingField: crate::LiteNetLib::ConnectionRequestResult,
            pub ConnectionTime: i64,
            pub ConnectionNumber: u8,
            pub RemoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>,
        }
        methods {
            inst fn Accept() -> __il::Gc<crate::LiteNetLib::NetPeer>;
            inst fn AcceptIfKey(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::LiteNetLib::NetPeer>;
            ctor fn New(connectionId: i64, connectionNumber: u8, netDataReader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, endPoint: __il::Gc<crate::System::Net::IPEndPoint>, listener: __il::Gc<crate::LiteNetLib::NetManager>);
            inst fn RejectForce_1() = "RejectForce";
            inst fn RejectForce_Il2CppArray2(rejectData: __il::Gc<__il::Il2CppArray<u8>>) = "RejectForce";
            inst fn RejectForce_Il2CppArray_i32_i32_0(rejectData: __il::Gc<__il::Il2CppArray<u8>>, start: i32, length: i32) = "RejectForce";
            inst fn RejectForce_NetDataWriter3(rejectData: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>) = "RejectForce";
            inst fn Reject_2() = "Reject";
            inst fn Reject_Il2CppArray3(rejectData: __il::Gc<__il::Il2CppArray<u8>>) = "Reject";
            inst fn Reject_Il2CppArray_i32_i32_1(rejectData: __il::Gc<__il::Il2CppArray<u8>>, start: i32, length: i32) = "Reject";
            inst fn Reject_Il2CppArray_i32_i32__cordl_bool0(rejectData: __il::Gc<__il::Il2CppArray<u8>>, start: i32, length: i32, force: bool) = "Reject";
            inst fn Reject_NetDataWriter4(rejectData: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>) = "Reject";
            inst fn TryActivate() -> bool;
            inst fn UpdateRequest(connRequest: __il::Gc<crate::LiteNetLib::NetConnectRequestPacket>);
            inst fn _ctor(connectionId: i64, connectionNumber: u8, netDataReader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, endPoint: __il::Gc<crate::System::Net::IPEndPoint>, listener: __il::Gc<crate::LiteNetLib::NetManager>) = ".ctor";
            inst fn get_Result() -> crate::LiteNetLib::ConnectionRequestResult;
            inst fn set_Result(value: crate::LiteNetLib::ConnectionRequestResult);
        }
    }
}
