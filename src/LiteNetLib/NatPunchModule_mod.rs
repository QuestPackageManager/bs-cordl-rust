use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+NatPunchModule")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NatPunchModule", feature = "LiteNetLib+NatPunchModule")]
    class NatPunchModule: __il::Il2CppObject {
        fields {
            pub _socket: __il::Gc<crate::LiteNetLib::NetSocket>,
            pub _requestEvents: __il::Gc<crate::System::Collections::Generic::Queue_1<crate::LiteNetLib::NatPunchModule_RequestEventData>>,
            pub _successEvents: __il::Gc<crate::System::Collections::Generic::Queue_1<crate::LiteNetLib::NatPunchModule_SuccessEventData>>,
            pub _cacheReader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>,
            pub _cacheWriter: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>,
            pub _netPacketProcessor: __il::Gc<crate::LiteNetLib::Utils::NetPacketProcessor>,
            pub _natPunchListener: __il::Gc<crate::LiteNetLib::INatPunchListener>,
        }
        consts {
            MaxTokenLength: i32 = 256i32;
        }
        types {
            #[cfg(feature = "LiteNetLib+NatPunchModule+NatIntroduceRequestPacket")]
            pub NatIntroduceRequestPacket = crate::LiteNetLib::NatPunchModule_NatIntroduceRequestPacket;
            #[cfg(feature = "LiteNetLib+NatPunchModule+NatIntroduceResponsePacket")]
            pub NatIntroduceResponsePacket = crate::LiteNetLib::NatPunchModule_NatIntroduceResponsePacket;
            #[cfg(feature = "LiteNetLib+NatPunchModule+NatPunchPacket")]
            pub NatPunchPacket = crate::LiteNetLib::NatPunchModule_NatPunchPacket;
            #[cfg(feature = "LiteNetLib+NatPunchModule+RequestEventData")]
            pub RequestEventData = crate::LiteNetLib::NatPunchModule_RequestEventData;
            #[cfg(feature = "LiteNetLib+NatPunchModule+SuccessEventData")]
            pub SuccessEventData = crate::LiteNetLib::NatPunchModule_SuccessEventData;
        }
        methods {
            inst fn Init(listener: __il::Gc<crate::LiteNetLib::INatPunchListener>);
            inst fn NatIntroduce(hostInternal: __il::Gc<crate::System::Net::IPEndPoint>, hostExternal: __il::Gc<crate::System::Net::IPEndPoint>, clientInternal: __il::Gc<crate::System::Net::IPEndPoint>, clientExternal: __il::Gc<crate::System::Net::IPEndPoint>, additionalInfo: __il::Gc<__il::Il2CppString>);
            ctor fn New(socket: __il::Gc<crate::LiteNetLib::NetSocket>);
            inst fn OnNatIntroductionRequest(req: __il::Gc<crate::LiteNetLib::NatPunchModule_NatIntroduceRequestPacket>, senderEndPoint: __il::Gc<crate::System::Net::IPEndPoint>);
            inst fn OnNatIntroductionResponse(req: __il::Gc<crate::LiteNetLib::NatPunchModule_NatIntroduceResponsePacket>);
            inst fn OnNatPunch(req: __il::Gc<crate::LiteNetLib::NatPunchModule_NatPunchPacket>, senderEndPoint: __il::Gc<crate::System::Net::IPEndPoint>);
            inst fn PollEvents();
            inst fn ProcessMessage(senderEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, packet: __il::Gc<crate::LiteNetLib::NetPacket>);
            inst fn Send<T>(packet: T, target: __il::Gc<crate::System::Net::IPEndPoint>);
            inst fn SendNatIntroduceRequest_IPEndPoint_Il2CppString1(masterServerEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, additionalInfo: __il::Gc<__il::Il2CppString>) = "SendNatIntroduceRequest";
            inst fn SendNatIntroduceRequest_Il2CppString_i32_Il2CppString0(host: __il::Gc<__il::Il2CppString>, port: i32, additionalInfo: __il::Gc<__il::Il2CppString>) = "SendNatIntroduceRequest";
            inst fn _ctor(socket: __il::Gc<crate::LiteNetLib::NetSocket>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+NatPunchModule+NatIntroduceRequestPacket")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NatPunchModule/NatIntroduceRequestPacket", feature = "LiteNetLib+NatPunchModule+NatIntroduceRequestPacket")]
    class NatPunchModule_NatIntroduceRequestPacket: __il::Il2CppObject {
        fields {
            pub _Internal_k__BackingField: __il::Gc<crate::System::Net::IPEndPoint>,
            pub _Token_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Internal() -> __il::Gc<crate::System::Net::IPEndPoint>;
            inst fn get_Token() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Internal(value: __il::Gc<crate::System::Net::IPEndPoint>);
            inst fn set_Token(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+NatPunchModule+NatIntroduceResponsePacket")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NatPunchModule/NatIntroduceResponsePacket", feature = "LiteNetLib+NatPunchModule+NatIntroduceResponsePacket")]
    class NatPunchModule_NatIntroduceResponsePacket: __il::Il2CppObject {
        fields {
            pub _Internal_k__BackingField: __il::Gc<crate::System::Net::IPEndPoint>,
            pub _External_k__BackingField: __il::Gc<crate::System::Net::IPEndPoint>,
            pub _Token_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_External() -> __il::Gc<crate::System::Net::IPEndPoint>;
            inst fn get_Internal() -> __il::Gc<crate::System::Net::IPEndPoint>;
            inst fn get_Token() -> __il::Gc<__il::Il2CppString>;
            inst fn set_External(value: __il::Gc<crate::System::Net::IPEndPoint>);
            inst fn set_Internal(value: __il::Gc<crate::System::Net::IPEndPoint>);
            inst fn set_Token(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+NatPunchModule+NatPunchPacket")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NatPunchModule/NatPunchPacket", feature = "LiteNetLib+NatPunchModule+NatPunchPacket")]
    class NatPunchModule_NatPunchPacket: __il::Il2CppObject {
        fields {
            pub _Token_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsExternal_k__BackingField: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_IsExternal() -> bool;
            inst fn get_Token() -> __il::Gc<__il::Il2CppString>;
            inst fn set_IsExternal(value: bool);
            inst fn set_Token(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+NatPunchModule+RequestEventData")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NatPunchModule/RequestEventData", feature = "LiteNetLib+NatPunchModule+RequestEventData")]
    struct NatPunchModule_RequestEventData {
        fields {
            pub LocalEndPoint: __il::Gc<crate::System::Net::IPEndPoint>,
            pub RemoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>,
            pub Token: __il::Gc<__il::Il2CppString>,
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+NatPunchModule+SuccessEventData")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NatPunchModule/SuccessEventData", feature = "LiteNetLib+NatPunchModule+SuccessEventData")]
    struct NatPunchModule_SuccessEventData {
        fields {
            pub TargetEndPoint: __il::Gc<crate::System::Net::IPEndPoint>,
            pub Type: crate::LiteNetLib::NatAddressType,
            pub Token: __il::Gc<__il::Il2CppString>,
        }
    }
}
