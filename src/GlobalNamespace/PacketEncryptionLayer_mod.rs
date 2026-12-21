use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PacketEncryptionLayer")]
cordl_type! {
    #[il2cpp("", "PacketEncryptionLayer", feature = "PacketEncryptionLayer")]
    class PacketEncryptionLayer: crate::LiteNetLib::Layers::PacketLayerBase {
        fields {
            pub statistics: __il::Gc<crate::GlobalNamespace::PacketEncryptionLayer_EncryptionStatistics>,
            pub _taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>,
            pub _encryptionStates: __il::Gc<crate::GlobalNamespace::ExpiringDictionary_2<__il::Gc<crate::System::Net::IPEndPoint>, __il::Gc<crate::GlobalNamespace::EncryptionUtility_IEncryptionState>>>,
            pub _pendingEncryptionStates: __il::Gc<crate::GlobalNamespace::ExpiringDictionary_2<__il::Gc<crate::System::Net::IPAddress>, __il::Gc<crate::GlobalNamespace::PacketEncryptionLayer_PendingEncryptionStateList>>>,
            pub _unencryptedTrafficFilter: __il::Gc<__il::Il2CppArray<u8>>,
            pub _filterUnencryptedTraffic_k__BackingField: bool,
            pub _enableStatistics_k__BackingField: bool,
        }
        consts {
            kEncryptedPacketType: u8 = 1u8;
            kEncryptionStateTimeoutMs: i64 = 300000i64;
            kPendingEncryptionStateTimeoutMs: i64 = 10000i64;
            kPlaintextPacketType: u8 = 0u8;
        }
        types {
            #[cfg(feature = "PacketEncryptionLayer+EncryptionStatistics")]
            pub EncryptionStatistics = crate::GlobalNamespace::PacketEncryptionLayer_EncryptionStatistics;
            #[cfg(feature = "PacketEncryptionLayer+PendingEncryptionStateList")]
            pub PendingEncryptionStateList = crate::GlobalNamespace::PacketEncryptionLayer_PendingEncryptionStateList;
        }
        methods {
            inst fn AddEncryptedEndpoint(endPoint: __il::Gc<crate::System::Net::IPEndPoint>, preMasterSecret: __il::Gc<__il::Il2CppArray<u8>>, serverRandom: __il::Gc<__il::Il2CppArray<u8>>, clientRandom: __il::Gc<__il::Il2CppArray<u8>>, isClient: bool) -> __il::Gc<crate::GlobalNamespace::EncryptionUtility_IEncryptionState>;
            inst fn AddEncryptedEndpointAsync(endPoint: __il::Gc<crate::System::Net::IPEndPoint>, preMasterSecret: __il::Gc<__il::Il2CppArray<u8>>, serverRandom: __il::Gc<__il::Il2CppArray<u8>>, clientRandom: __il::Gc<__il::Il2CppArray<u8>>, isClient: bool) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::EncryptionUtility_IEncryptionState>>>;
            inst fn AddPendingEncryptedEndpointAsync(endPoint: __il::Gc<crate::System::Net::IPEndPoint>, preMasterSecret: __il::Gc<__il::Il2CppArray<u8>>, serverRandom: __il::Gc<__il::Il2CppArray<u8>>, clientRandom: __il::Gc<__il::Il2CppArray<u8>>, isClient: bool) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            static fn Log(message: __il::Gc<__il::Il2CppString>);
            inst fn MatchesFilter(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) -> bool;
            ctor fn New(timeProvider: __il::Gc<crate::BGNet::Core::ITimeProvider>, taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>);
            inst fn PollUpdate();
            virtual(4) fn ProcessInboundPacket(remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, data: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>, offset: __il::ByRefMut<i32>, length: __il::ByRefMut<i32>);
            inst fn ProcessInboundPacketInternal(remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, data: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>, offset: __il::ByRefMut<i32>, length: __il::ByRefMut<i32>, encrypted: __il::ByRefMut<bool>) -> bool;
            virtual(5) fn ProcessOutBoundPacket(remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, data: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>, offset: __il::ByRefMut<i32>, length: __il::ByRefMut<i32>);
            inst fn ProcessOutBoundPacketInternal(remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, data: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>, offset: __il::ByRefMut<i32>, length: __il::ByRefMut<i32>, encrypted: __il::ByRefMut<bool>) -> bool;
            inst fn PromotePendingEncryptionState(endPoint: __il::Gc<crate::System::Net::IPEndPoint>, state: __il::Gc<crate::GlobalNamespace::EncryptionUtility_IEncryptionState>);
            inst fn RemoveAllEndpoints();
            inst fn RemoveEncryptedEndpoint(endPoint: __il::Gc<crate::System::Net::IPEndPoint>, encryptedState: __il::Gc<crate::GlobalNamespace::EncryptionUtility_IEncryptionState>) -> bool;
            inst fn SetUnencryptedTrafficFilter(unencryptedTrafficFilter: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn TryGetEncryptionState(endPoint: __il::Gc<crate::System::Net::IPEndPoint>, state: __il::ByRefMut<__il::Gc<crate::GlobalNamespace::EncryptionUtility_IEncryptionState>>) -> bool;
            inst fn TryGetPendingEncryptionState(endPoint: __il::Gc<crate::System::Net::IPEndPoint>, state: __il::ByRefMut<__il::Gc<crate::GlobalNamespace::EncryptionUtility_IEncryptionState>>) -> bool;
            inst fn TryGetPotentialPendingEncryptionStates(endPoint: __il::Gc<crate::System::Net::IPEndPoint>, encryptionStates: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::EncryptionUtility_IEncryptionState>>>>) -> bool;
            inst fn _ctor(timeProvider: __il::Gc<crate::BGNet::Core::ITimeProvider>, taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>) = ".ctor";
            inst fn get_enableStatistics() -> bool;
            inst fn get_filterUnencryptedTraffic() -> bool;
            inst fn set_enableStatistics(value: bool);
            inst fn set_filterUnencryptedTraffic(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_PacketEncryptionLayer+EncryptionStatistics")]
cordl_type! {
    #[il2cpp("", "PacketEncryptionLayer/EncryptionStatistics", feature = "PacketEncryptionLayer+EncryptionStatistics")]
    class PacketEncryptionLayer_EncryptionStatistics: __il::Il2CppObject {
        fields {
            pub _packetsReceivedPlaintext: i64,
            pub _packetsReceivedEncrypted: i64,
            pub _packetsReceivedRejected: i64,
            pub _packetsSentPlaintext: i64,
            pub _packetsSentEncrypted: i64,
            pub _packetsSentRejected: i64,
            pub _encryptionProcessingTime: i64,
            pub _decryptionProcessingTime: i64,
        }
        methods {
            inst fn AddDecryptionProcessingTime(_cordl_time: i64);
            inst fn AddEncryptionProcessingTime(_cordl_time: i64);
            inst fn IncrementPacketsReceivedEncrypted();
            inst fn IncrementPacketsReceivedPlaintext();
            inst fn IncrementPacketsReceivedRejected();
            inst fn IncrementPacketsSentEncrypted();
            inst fn IncrementPacketsSentPlaintext();
            inst fn IncrementPacketsSentRejected();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_decryptionProcessingTime() -> i64;
            inst fn get_encryptionProcessingTime() -> i64;
            inst fn get_packetsReceivedEncrypted() -> i64;
            inst fn get_packetsReceivedPlaintext() -> i64;
            inst fn get_packetsReceivedRejected() -> i64;
            inst fn get_packetsSentEncrypted() -> i64;
            inst fn get_packetsSentPlaintext() -> i64;
            inst fn get_packetsSentRejected() -> i64;
        }
    }
}
#[cfg(feature = "cordl_class_PacketEncryptionLayer+PendingEncryptionStateList")]
cordl_type! {
    #[il2cpp("", "PacketEncryptionLayer/PendingEncryptionStateList", feature = "PacketEncryptionLayer+PendingEncryptionStateList")]
    class PacketEncryptionLayer_PendingEncryptionStateList: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _pendingStatesByPort: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::GlobalNamespace::EncryptionUtility_IEncryptionState>>>,
        }
        methods {
            inst fn Add(port: i32, encryptionState: __il::Gc<crate::GlobalNamespace::EncryptionUtility_IEncryptionState>);
            inst fn Dispose();
            inst fn GetSortedEncryptionStates(port: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::EncryptionUtility_IEncryptionState>>>;
            ctor fn New();
            inst fn Remove_EncryptionUtility_IEncryptionState1(port: i32, encryptionState: __il::Gc<crate::GlobalNamespace::EncryptionUtility_IEncryptionState>) -> bool = "Remove";
            inst fn Remove_i32_0(port: i32) -> bool = "Remove";
            inst fn TryGetEncryptionState(port: i32, encryptionState: __il::ByRefMut<__il::Gc<crate::GlobalNamespace::EncryptionUtility_IEncryptionState>>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_isEmpty() -> bool;
        }
    }
}
