use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+PlatformInternal")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "PlatformInternal", feature = "Oculus+Platform+PlatformInternal")]
    class PlatformInternal: __il::Il2CppObject {
        types {
            #[cfg(feature = "Oculus+Platform+PlatformInternal+HTTP")]
            pub HTTP = crate::Oculus::Platform::PlatformInternal_HTTP;
            #[cfg(feature = "Oculus+Platform+PlatformInternal+MessageTypeInternal")]
            pub MessageTypeInternal = crate::Oculus::Platform::PlatformInternal_MessageTypeInternal;
            #[cfg(feature = "Oculus+Platform+PlatformInternal+Users")]
            pub Users = crate::Oculus::Platform::PlatformInternal_Users;
        }
        methods {
            static fn CrashApplication();
            static fn InitializeStandaloneAsync(appID: u64, accessToken: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::PlatformInitialize>>>;
            static fn ParseMessageHandle(messageHandle: crate::System::IntPtr, messageType: crate::Oculus::Platform::Message_MessageType) -> __il::Gc<crate::Oculus::Platform::Message>;
        }
    }
}
#[cfg(feature = "cordl_class_Oculus+Platform+PlatformInternal+HTTP")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "PlatformInternal/HTTP", feature = "Oculus+Platform+PlatformInternal+HTTP")]
    class PlatformInternal_HTTP: __il::Il2CppObject {
        methods {
            static fn SetHttpTransferUpdateCallback(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<__il::Gc<crate::Oculus::Platform::Models::HttpTransferUpdate>>>);
        }
    }
}
#[cfg(feature = "cordl_class_Oculus+Platform+PlatformInternal+MessageTypeInternal")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "PlatformInternal/MessageTypeInternal")]
    enum PlatformInternal_MessageTypeInternal: u32 {
        AbuseReport_LaunchAdvancedReportFlow = 1286683246u32,
        Application_ExecuteCoordinatedLaunch = 645772532u32,
        Application_GetInstalledApplications = 1376744524u32,
        Avatar_UpdateMetaData = 2077219214u32,
        Cal_FinalizeApplication = 497667029u32,
        Cal_GetSuggestedApplications = 1450209301u32,
        Cal_ProposeApplication = 1317270237u32,
        Colocation_GetCurrentMapUuid = 878018226u32,
        Colocation_RequestMap = 840263277u32,
        Colocation_ShareMap = 409847005u32,
        DeviceApplicationIntegrity_GetAttestationToken = 271557598u32,
        GraphAPI_Get = 822018158u32,
        GraphAPI_Post = 1990567876u32,
        HTTP_Get = 1874211363u32,
        HTTP_GetToFile = 1317133401u32,
        HTTP_MultiPartPost = 1480774160u32,
        HTTP_Post = 1798743375u32,
        Livestreaming_IsAllowedForApplication = 191729014u32,
        Livestreaming_StartPartyStream = 2066701532u32,
        Livestreaming_StartStream = 1343932350u32,
        Livestreaming_StopPartyStream = 661065560u32,
        Livestreaming_StopStream = 1155796426u32,
        Livestreaming_UpdateMicStatus = 475495815u32,
        NetSync_Connect = 1684899167u32,
        NetSync_Disconnect = 359268021u32,
        NetSync_GetSessions = 1859521077u32,
        NetSync_GetVoipAttenuation = 288016919u32,
        NetSync_GetVoipAttenuationDefault = 1467721888u32,
        NetSync_SetVoipAttenuation = 882366454u32,
        NetSync_SetVoipAttenuationModel = 1788128654u32,
        NetSync_SetVoipChannelCfg = 1553310963u32,
        NetSync_SetVoipGroup = 1477614734u32,
        NetSync_SetVoipListentoChannels = 1590749746u32,
        NetSync_SetVoipMicSource = 855832432u32,
        NetSync_SetVoipSessionMuted = 1434844938u32,
        NetSync_SetVoipSpeaktoChannels = 766496213u32,
        NetSync_SetVoipStreamMode = 1742839095u32,
        Party_Create = 450042703u32,
        Party_GatherInApplication = 1921499523u32,
        Party_Get = 1586058173u32,
        Party_GetCurrentForUser = 1489764138u32,
        Party_Invite = 901104867u32,
        Party_Join = 1744993395u32,
        Party_Leave = 848430801u32,
        RichPresence_SetDestination = 1328734477u32,
        RichPresence_SetIsJoinable = 1050353505u32,
        RichPresence_SetLobbySession = 1895893271u32,
        RichPresence_SetMatchSession = 1675623566u32,
        Room_CreateOrUpdateAndJoinNamed = 2089683601u32,
        Room_GetNamedRooms = 125660812u32,
        Room_GetSocialRooms = 1636310390u32,
        User_CancelRecordingForReportFlow = 65065289u32,
        User_GetUserCapabilities = 303837564u32,
        User_LaunchReportFlow = 1449304081u32,
        User_LaunchReportFlow2 = 2139314275u32,
        User_NewEntitledTestUser = 292822787u32,
        User_NewTestUser = 921194380u32,
        User_NewTestUserFriends = 517416647u32,
        User_StartRecordingForReportFlow = 1819161571u32,
        User_StopRecordingAndLaunchReportFlow = 1618513035u32,
        User_StopRecordingAndLaunchReportFlow2 = 432190251u32,
        User_TestUserCreateDeviceManifest = 1701884605u32,
        Voip_ReportAppVoipSessions = 408048078u32,
    }
}
#[cfg(feature = "cordl_class_Oculus+Platform+PlatformInternal+Users")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "PlatformInternal/Users", feature = "Oculus+Platform+PlatformInternal+Users")]
    class PlatformInternal_Users: __il::Il2CppObject {
        methods {
            static fn GetLinkedAccounts(providers: __il::Gc<__il::Il2CppArray<crate::Oculus::Platform::ServiceProvider>>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::LinkedAccountList>>>;
        }
    }
}
