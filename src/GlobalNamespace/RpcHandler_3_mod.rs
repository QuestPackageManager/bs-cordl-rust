use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RpcHandler_3")]
cordl_type! {
    #[il2cpp("", "RpcHandler`3", feature = "RpcHandler_3")]
    class RpcHandler_3<TMessageType, TType, TConnectedPlayer>: __il::Il2CppObject {
        fields {
            pub _multiplayerSessionMessageProcessor: __il::Gc<crate::GlobalNamespace::IMultiplayerSessionMessageProcessor_2<TMessageType, TConnectedPlayer>>,
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IMultiplayerSessionManager_1<TConnectedPlayer>>,
            pub _rpcSerializer: __il::Gc<crate::GlobalNamespace::NetworkPacketSerializer_2<TType, TConnectedPlayer>>,
            pub _messageType: TMessageType,
        }
        methods {
            inst fn Destroy();
            inst fn EnqueueRpc_0<T>() = "EnqueueRpc";
            inst fn EnqueueRpc_T0_1<T, T0>(value0: T0) = "EnqueueRpc";
            inst fn EnqueueRpc_T0_T1_2<T, T0, T1>(value0: T0, value1: T1) = "EnqueueRpc";
            inst fn EnqueueRpc_T0_T1_T2_3<T, T0, T1, T2>(value0: T0, value1: T1, value2: T2) = "EnqueueRpc";
            inst fn EnqueueRpc_T0_T1_T2_T3_4<T, T0, T1, T2, T3>(value0: T0, value1: T1, value2: T2, value3: T3) = "EnqueueRpc";
            ctor fn New(multiplayerSessionMessageProcessor: __il::Gc<crate::GlobalNamespace::IMultiplayerSessionMessageProcessor_2<TMessageType, TConnectedPlayer>>, multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IMultiplayerSessionManager_1<TConnectedPlayer>>, messageType: TMessageType);
            inst fn RegisterCallbackWithTime_Action_2_0<T>(_cordl_type: TType, callback: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, i64>>) = "RegisterCallbackWithTime";
            inst fn RegisterCallbackWithTime_Action_3_1<T, T0>(_cordl_type: TType, callback: __il::Gc<crate::System::Action_3<__il::Gc<__il::Il2CppString>, i64, T0>>) = "RegisterCallbackWithTime";
            inst fn RegisterCallbackWithTime_Action_4_2<T, T0, T1>(_cordl_type: TType, callback: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, i64, T0, T1>>) = "RegisterCallbackWithTime";
            inst fn RegisterCallbackWithTime_Action_5_3<T, T0, T1, T2>(_cordl_type: TType, callback: __il::Gc<crate::System::Action_5<__il::Gc<__il::Il2CppString>, i64, T0, T1, T2>>) = "RegisterCallbackWithTime";
            inst fn RegisterCallbackWithTime_Action_6_4<T, T0, T1, T2, T3>(_cordl_type: TType, callback: __il::Gc<crate::System::Action_6<__il::Gc<__il::Il2CppString>, i64, T0, T1, T2, T3>>) = "RegisterCallbackWithTime";
            inst fn RegisterCallback_Action_1_0<T>(_cordl_type: TType, callback: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>) = "RegisterCallback";
            inst fn RegisterCallback_Action_2_1<T, T0>(_cordl_type: TType, callback: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, T0>>) = "RegisterCallback";
            inst fn RegisterCallback_Action_2_5<T>(_cordl_type: TType, callback: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::IConnectedPlayer>, T>>) = "RegisterCallback";
            inst fn RegisterCallback_Action_3_2<T, T0, T1>(_cordl_type: TType, callback: __il::Gc<crate::System::Action_3<__il::Gc<__il::Il2CppString>, T0, T1>>) = "RegisterCallback";
            inst fn RegisterCallback_Action_4_3<T, T0, T1, T2>(_cordl_type: TType, callback: __il::Gc<crate::System::Action_4<__il::Gc<__il::Il2CppString>, T0, T1, T2>>) = "RegisterCallback";
            inst fn RegisterCallback_Action_5_4<T, T0, T1, T2, T3>(_cordl_type: TType, callback: __il::Gc<crate::System::Action_5<__il::Gc<__il::Il2CppString>, T0, T1, T2, T3>>) = "RegisterCallback";
            inst fn _ctor(multiplayerSessionMessageProcessor: __il::Gc<crate::GlobalNamespace::IMultiplayerSessionMessageProcessor_2<TMessageType, TConnectedPlayer>>, multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IMultiplayerSessionManager_1<TConnectedPlayer>>, messageType: TMessageType) = ".ctor";
        }
    }
}
