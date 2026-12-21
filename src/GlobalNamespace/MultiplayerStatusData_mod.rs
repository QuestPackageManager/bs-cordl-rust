use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerStatusData")]
cordl_type! {
    #[il2cpp("", "MultiplayerStatusData", feature = "MultiplayerStatusData")]
    class MultiplayerStatusData: __il::Il2CppObject {
        fields {
            pub minimum_app_version: __il::Gc<__il::Il2CppString>,
            pub status: crate::GlobalNamespace::MultiplayerStatusData_AvailabilityStatus,
            pub maintenance_start_time: i64,
            pub maintenance_end_time: i64,
            pub user_message: __il::Gc<crate::GlobalNamespace::MultiplayerStatusData_UserMessage>,
            pub use_gamelift: bool,
            pub use_local_server: bool,
            pub local_server_port: i32,
            pub use_xplatform_auth: bool,
            pub use_gamelift_udp_ping_beacons: bool,
        }
        types {
            #[cfg(feature = "MultiplayerStatusData+AvailabilityStatus")]
            pub AvailabilityStatus = crate::GlobalNamespace::MultiplayerStatusData_AvailabilityStatus;
            #[cfg(feature = "MultiplayerStatusData+UserMessage")]
            pub UserMessage = crate::GlobalNamespace::MultiplayerStatusData_UserMessage;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_localServerPort() -> i32;
            inst fn get_maintenanceEndTime() -> i64;
            inst fn get_maintenanceStartTime() -> i64;
            inst fn get_minimumAppVersion() -> __il::Gc<__il::Il2CppString>;
            inst fn get_useGameLiftUdpPingBeacons() -> bool;
            inst fn get_useGamelift() -> bool;
            inst fn get_useLocalServer() -> bool;
            inst fn get_useXPlatformAuth() -> bool;
            inst fn get_userMessage() -> __il::Gc<crate::GlobalNamespace::MultiplayerStatusData_UserMessage>;
            inst fn set_localServerPort(value: i32);
            inst fn set_maintenanceEndTime(value: i64);
            inst fn set_maintenanceStartTime(value: i64);
            inst fn set_minimumAppVersion(value: __il::Gc<__il::Il2CppString>);
            inst fn set_useGameLiftUdpPingBeacons(value: bool);
            inst fn set_useGamelift(value: bool);
            inst fn set_useLocalServer(value: bool);
            inst fn set_useXPlatformAuth(value: bool);
            inst fn set_userMessage(value: __il::Gc<crate::GlobalNamespace::MultiplayerStatusData_UserMessage>);
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerStatusData+AvailabilityStatus")]
cordl_type! {
    #[il2cpp("", "MultiplayerStatusData/AvailabilityStatus")]
    enum MultiplayerStatusData_AvailabilityStatus: i32 {
        MaintenanceUpcoming = 1i32,
        Offline = 2i32,
        Online = 0i32,
    }
}
#[cfg(feature = "cordl_class_MultiplayerStatusData+UserMessage")]
cordl_type! {
    #[il2cpp("", "MultiplayerStatusData/UserMessage", feature = "MultiplayerStatusData+UserMessage")]
    class MultiplayerStatusData_UserMessage: __il::Il2CppObject {
        fields {
            pub localizations: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MultiplayerStatusData_UserMessage_LocalizedMessage>>>,
        }
        types {
            #[cfg(feature = "MultiplayerStatusData+UserMessage+LocalizedMessage")]
            pub LocalizedMessage = crate::GlobalNamespace::MultiplayerStatusData_UserMessage_LocalizedMessage;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerStatusData+UserMessage+LocalizedMessage")]
cordl_type! {
    #[il2cpp("", "MultiplayerStatusData/UserMessage/LocalizedMessage", feature = "MultiplayerStatusData+UserMessage+LocalizedMessage")]
    class MultiplayerStatusData_UserMessage_LocalizedMessage: __il::Il2CppObject {
        fields {
            pub language: __il::Gc<__il::Il2CppString>,
            pub message: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
