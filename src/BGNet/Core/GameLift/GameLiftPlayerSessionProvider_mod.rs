use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGNet+Core+GameLift+GameLiftPlayerSessionProvider")]
cordl_type! {
    #[il2cpp("BGNet.Core.GameLift", "GameLiftPlayerSessionProvider", feature = "BGNet+Core+GameLift+GameLiftPlayerSessionProvider")]
    class GameLiftPlayerSessionProvider: __il::Il2CppObject {
        implements {
            crate::BGNet::Core::GameLift::IGameLiftPlayerSessionProvider,
            crate::GlobalNamespace::IPollable,
            crate::System::IDisposable,
        }
        fields {
            pub _udpPingEndpoints: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Net::IPEndPoint>>>,
            pub _udpPingClients: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Net::Sockets::UdpClient>>>,
            pub _networkConfig: __il::Gc<crate::GlobalNamespace::INetworkConfig>,
            pub _graphAPIClient: __il::Gc<crate::GlobalNamespace::GraphAPIClient>,
            pub _pingAverages: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::RollingAverage>>>,
            pub _multiplayerStatusModel: __il::Gc<crate::GlobalNamespace::IMultiplayerStatusModel>,
            pub _disposeInitiated: bool,
            pub _pingCount: i32,
            pub _lastPingTime: i64,
            pub _multiplayerStatusDataFetched: bool,
            pub _useGameLiftUdpPingBeacons: bool,
        }
        consts {
            kCancelMatchmakingRequestTimeoutSeconds: i32 = 5i32;
            kCancelMatchmakingTicketPath: &'static str = "beat_saber_multiplayer_cancel_matchmaking_ticket";
            kGameLiftUdpPingBeaconEndpointPort: i32 = 7770i32;
            kGameLiftUdpPingBeaconMessage: &'static str = "Ping";
            kGetMatchmakingInstancePath: &'static str = "beat_saber_get_multiplayer_instance";
            kMatchmakingTimeoutMs: i32 = 120000i32;
            kMaxPingCount: i32 = 10i32;
            kPingFrequencyMs: i32 = 3000i32;
        }
        methods {
            inst fn Dispose();
            inst fn GetAverageLatencies() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, i64>>;
            static fn GetAwsGameLiftRegionEndpoint(awsRegion: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetGameLiftPlayerSessionInfo(authenticationTokenProvider: __il::Gc<crate::GlobalNamespace::IAuthenticationTokenProvider>, userId: __il::Gc<__il::Il2CppString>, beatmapLevelSelectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, gameplayServerConfiguration: crate::GlobalNamespace::GameplayServerConfiguration, secret: __il::Gc<__il::Il2CppString>, code: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::BGNet::Core::GameLift::PlayerSessionInfo>>>;
            static fn GetGameLiftUdpPingBeaconEndpoint(awsRegion: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetMultiplayerStatusData() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn GetXPlatformAccessToken(authenticationTokenProvider: __il::Gc<crate::GlobalNamespace::IAuthenticationTokenProvider>, cancellationToken: crate::System::Threading::CancellationToken, skipCache: bool) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::XPlatformAccessTokenData>>;
            ctor fn New(networkConfig: __il::Gc<crate::GlobalNamespace::INetworkConfig>, multiplayerStatusModel: __il::Gc<crate::GlobalNamespace::IMultiplayerStatusModel>, metaApiUserAgentProvider: __il::Gc<crate::OculusStudios::MetaNetworking::Utils::IMetaApiUserAgentProvider>);
            inst fn PingAllAwsGameLiftRegions();
            inst fn PingAllAwsGameLiftRegionsUsingGameLiftUdpPingBeacons();
            inst fn PingRegionAsync(awsRegion: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, i64>>>;
            inst fn PingRegionUsingGameLiftUdpPingBeaconAsync(awsRegion: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, crate::System::Nullable_1<i64>>>>;
            inst fn PollUpdate();
            inst fn _PingAllAwsGameLiftRegionsUsingGameLiftUdpPingBeacons_b__28_0(region: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, crate::System::Nullable_1<i64>>>> = "<PingAllAwsGameLiftRegionsUsingGameLiftUdpPingBeacons>b__28_0";
            inst fn _PingAllAwsGameLiftRegions_b__24_0(region: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, i64>>> = "<PingAllAwsGameLiftRegions>b__24_0";
            inst fn _ctor(networkConfig: __il::Gc<crate::GlobalNamespace::INetworkConfig>, multiplayerStatusModel: __il::Gc<crate::GlobalNamespace::IMultiplayerStatusModel>, metaApiUserAgentProvider: __il::Gc<crate::OculusStudios::MetaNetworking::Utils::IMetaApiUserAgentProvider>) = ".ctor";
        }
    }
}
