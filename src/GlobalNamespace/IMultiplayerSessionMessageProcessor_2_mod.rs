use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IMultiplayerSessionMessageProcessor_2")]
cordl_type! {
    #[il2cpp("", "IMultiplayerSessionMessageProcessor`2", feature = "IMultiplayerSessionMessageProcessor_2")]
    interface IMultiplayerSessionMessageProcessor_2<TMessageType, TConnectedPlayer>, contract = IMultiplayerSessionMessageProcessor_2_Methods {
        methods {
            virtual(0) fn RegisterCallback<T>(serializerType: TMessageType, callback: __il::Gc<crate::System::Action_2<T, TConnectedPlayer>>, constructor: __il::Gc<crate::System::Func_1<T>>);
            virtual(2) fn RegisterSerializer(serializerType: TMessageType, subSerializer: __il::Gc<crate::GlobalNamespace::INetworkPacketSubSerializer_1<TConnectedPlayer>>);
            virtual(1) fn UnregisterCallback<T>(serializerType: TMessageType);
            virtual(3) fn UnregisterSerializer(serializerType: TMessageType, subSerializer: __il::Gc<crate::GlobalNamespace::INetworkPacketSubSerializer_1<TConnectedPlayer>>);
        }
    }
}
