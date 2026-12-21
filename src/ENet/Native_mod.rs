use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ENet+Native")]
cordl_type! {
    #[il2cpp("ENet", "Native", feature = "ENet+Native")]
    class Native: __il::Il2CppObject {
        consts {
            cryptoNativeLibrary: &'static str = "crypto";
            nativeLibrary: &'static str = "enet";
            sslNativeLibrary: &'static str = "ssl";
        }
        methods {
            static fn OPENSSL_init_crypto(opts: u64, settings: crate::System::IntPtr) -> i32;
            static fn OPENSSL_init_ssl(opts: u64, settings: crate::System::IntPtr) -> i32;
            static fn enet_address_get_hostname(address: __il::ByRefMut<crate::ENet::ENetAddress>, hostName: __il::Gc<crate::System::Text::StringBuilder>, nameLength: crate::System::IntPtr) -> i32;
            static fn enet_address_get_ip(address: __il::ByRefMut<crate::ENet::ENetAddress>, ip: __il::Gc<crate::System::Text::StringBuilder>, ipLength: crate::System::IntPtr) -> i32;
            static fn enet_address_set_hostname(address: __il::ByRefMut<crate::ENet::ENetAddress>, hostName: __il::Gc<__il::Il2CppString>) -> i32;
            static fn enet_address_set_ip(address: __il::ByRefMut<crate::ENet::ENetAddress>, ip: __il::Gc<__il::Il2CppString>) -> i32;
            static fn enet_crc64(buffers: crate::System::IntPtr, bufferCount: i32) -> u64;
            static fn enet_deinitialize();
            static fn enet_host_bandwidth_limit(host: crate::System::IntPtr, incomingBandwidth: u32, outgoingBandwidth: u32);
            static fn enet_host_broadcast(host: crate::System::IntPtr, channelID: u8, packet: crate::System::IntPtr);
            static fn enet_host_broadcast_exclude(host: crate::System::IntPtr, channelID: u8, packet: crate::System::IntPtr, excludedPeer: crate::System::IntPtr);
            static fn enet_host_broadcast_selective(host: crate::System::IntPtr, channelID: u8, packet: crate::System::IntPtr, peers: __il::Gc<__il::Il2CppArray<crate::System::IntPtr>>, peersLength: crate::System::IntPtr);
            static fn enet_host_channel_limit(host: crate::System::IntPtr, channelLimit: crate::System::IntPtr);
            static fn enet_host_check_events(host: crate::System::IntPtr, event: __il::ByRefMut<crate::ENet::ENetEvent>) -> i32;
            static fn enet_host_connect(host: crate::System::IntPtr, address: __il::ByRefMut<crate::ENet::ENetAddress>, channelCount: crate::System::IntPtr, data: u32) -> crate::System::IntPtr;
            static fn enet_host_create_ByRefMut0(address: __il::ByRefMut<crate::ENet::ENetAddress>, peerLimit: crate::System::IntPtr, channelLimit: crate::System::IntPtr, incomingBandwidth: u32, outgoingBandwidth: u32, bufferSize: i32) -> crate::System::IntPtr = "enet_host_create";
            static fn enet_host_create_IntPtr1(address: crate::System::IntPtr, peerLimit: crate::System::IntPtr, channelLimit: crate::System::IntPtr, incomingBandwidth: u32, outgoingBandwidth: u32, bufferSize: i32) -> crate::System::IntPtr = "enet_host_create";
            static fn enet_host_create_ssl_ByRefMut0(address: __il::ByRefMut<crate::ENet::ENetAddress>, peerLimit: crate::System::IntPtr, channelLimit: crate::System::IntPtr, incomingBandwidth: u32, outgoingBandwidth: u32, bufferSize: i32, sslConfiguration: __il::ByRefMut<crate::ENet::ENetSslConfiguration>) -> crate::System::IntPtr = "enet_host_create_ssl";
            static fn enet_host_create_ssl_IntPtr1(address: crate::System::IntPtr, peerLimit: crate::System::IntPtr, channelLimit: crate::System::IntPtr, incomingBandwidth: u32, outgoingBandwidth: u32, bufferSize: i32, sslConfiguration: __il::ByRefMut<crate::ENet::ENetSslConfiguration>) -> crate::System::IntPtr = "enet_host_create_ssl";
            static fn enet_host_destroy(host: crate::System::IntPtr);
            static fn enet_host_flush(host: crate::System::IntPtr);
            static fn enet_host_get_bytes_received(host: crate::System::IntPtr) -> u32;
            static fn enet_host_get_bytes_sent(host: crate::System::IntPtr) -> u32;
            static fn enet_host_get_packets_received(host: crate::System::IntPtr) -> u32;
            static fn enet_host_get_packets_sent(host: crate::System::IntPtr) -> u32;
            static fn enet_host_get_peers_count(host: crate::System::IntPtr) -> u32;
            static fn enet_host_prevent_connections(host: crate::System::IntPtr, state: u8);
            static fn enet_host_service(host: crate::System::IntPtr, event: __il::ByRefMut<crate::ENet::ENetEvent>, timeout: u32) -> i32;
            static fn enet_host_set_checksum_callback(host: crate::System::IntPtr, callback: crate::System::IntPtr);
            static fn enet_host_set_intercept_callback(host: crate::System::IntPtr, callback: crate::System::IntPtr);
            static fn enet_host_set_max_duplicate_peers(host: crate::System::IntPtr, number: u16);
            static fn enet_initialize() -> i32;
            static fn enet_initialize_with_callbacks(version: u32, inits: __il::ByRefMut<crate::ENet::ENetCallbacks>) -> i32;
            static fn enet_linked_version() -> u32;
            static fn enet_packet_check_references(packet: crate::System::IntPtr) -> i32;
            static fn enet_packet_create_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>, dataLength: crate::System::IntPtr, flags: crate::ENet::PacketFlags) -> crate::System::IntPtr = "enet_packet_create";
            static fn enet_packet_create_IntPtr1(data: crate::System::IntPtr, dataLength: crate::System::IntPtr, flags: crate::ENet::PacketFlags) -> crate::System::IntPtr = "enet_packet_create";
            static fn enet_packet_create_offset_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>, dataLength: crate::System::IntPtr, dataOffset: crate::System::IntPtr, flags: crate::ENet::PacketFlags) -> crate::System::IntPtr = "enet_packet_create_offset";
            static fn enet_packet_create_offset_IntPtr1(data: crate::System::IntPtr, dataLength: crate::System::IntPtr, dataOffset: crate::System::IntPtr, flags: crate::ENet::PacketFlags) -> crate::System::IntPtr = "enet_packet_create_offset";
            static fn enet_packet_dispose(packet: crate::System::IntPtr);
            static fn enet_packet_get_data(packet: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn enet_packet_get_length(packet: crate::System::IntPtr) -> i32;
            static fn enet_packet_get_user_data(packet: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn enet_packet_set_free_callback(packet: crate::System::IntPtr, callback: crate::System::IntPtr);
            static fn enet_packet_set_user_data(packet: crate::System::IntPtr, userData: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn enet_peer_disconnect(peer: crate::System::IntPtr, data: u32);
            static fn enet_peer_disconnect_later(peer: crate::System::IntPtr, data: u32);
            static fn enet_peer_disconnect_now(peer: crate::System::IntPtr, data: u32);
            static fn enet_peer_get_bytes_received(peer: crate::System::IntPtr) -> u64;
            static fn enet_peer_get_bytes_sent(peer: crate::System::IntPtr) -> u64;
            static fn enet_peer_get_data(peer: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn enet_peer_get_id(peer: crate::System::IntPtr) -> u32;
            static fn enet_peer_get_ip(peer: crate::System::IntPtr, ip: __il::Gc<__il::Il2CppArray<u8>>, ipLength: crate::System::IntPtr) -> i32;
            static fn enet_peer_get_last_rtt(peer: crate::System::IntPtr) -> u32;
            static fn enet_peer_get_lastreceivetime(peer: crate::System::IntPtr) -> u32;
            static fn enet_peer_get_lastsendtime(peer: crate::System::IntPtr) -> u32;
            static fn enet_peer_get_mtu(peer: crate::System::IntPtr) -> u32;
            static fn enet_peer_get_packets_lost(peer: crate::System::IntPtr) -> u64;
            static fn enet_peer_get_packets_sent(peer: crate::System::IntPtr) -> u64;
            static fn enet_peer_get_packets_throttle(peer: crate::System::IntPtr) -> f32;
            static fn enet_peer_get_port(peer: crate::System::IntPtr) -> u16;
            static fn enet_peer_get_rtt(peer: crate::System::IntPtr) -> u32;
            static fn enet_peer_get_state(peer: crate::System::IntPtr) -> crate::ENet::PeerState;
            static fn enet_peer_ping(peer: crate::System::IntPtr);
            static fn enet_peer_ping_interval(peer: crate::System::IntPtr, pingInterval: u32);
            static fn enet_peer_receive(peer: crate::System::IntPtr, channelID: __il::ByRefMut<u8>) -> crate::System::IntPtr;
            static fn enet_peer_reset(peer: crate::System::IntPtr);
            static fn enet_peer_send(peer: crate::System::IntPtr, channelID: u8, packet: crate::System::IntPtr) -> i32;
            static fn enet_peer_set_data(peer: crate::System::IntPtr, data: crate::System::IntPtr);
            static fn enet_peer_throttle_configure(peer: crate::System::IntPtr, interval: u32, acceleration: u32, deceleration: u32, threshold: u32);
            static fn enet_peer_timeout(peer: crate::System::IntPtr, timeoutLimit: u32, timeoutMinimum: u32, timeoutMaximum: u32);
            static fn enet_time_get() -> u32;
        }
    }
}
