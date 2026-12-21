use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Message")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Message", feature = "Oculus+Platform+Message")]
    class Message: __il::Il2CppObject {
        fields {
            pub _cordl_type: crate::Oculus::Platform::Message_MessageType,
            pub requestID: u64,
            pub error: __il::Gc<crate::Oculus::Platform::Models::Error>,
        }
        types {
            #[cfg(feature = "Oculus+Platform+Message+Callback")]
            pub Callback = crate::Oculus::Platform::Message_Callback;
            #[cfg(feature = "Oculus+Platform+Message+ExtraMessageTypesHandler")]
            pub ExtraMessageTypesHandler = crate::Oculus::Platform::Message_ExtraMessageTypesHandler;
            #[cfg(feature = "Oculus+Platform+Message+MessageType")]
            pub MessageType = crate::Oculus::Platform::Message_MessageType;
        }
        methods {
            virtual(1) fn Finalize();
            virtual(7) fn GetAbuseReportRecording() -> __il::Gc<crate::Oculus::Platform::Models::AbuseReportRecording>;
            virtual(8) fn GetAchievementDefinitions() -> __il::Gc<crate::Oculus::Platform::Models::AchievementDefinitionList>;
            virtual(9) fn GetAchievementProgressList() -> __il::Gc<crate::Oculus::Platform::Models::AchievementProgressList>;
            virtual(10) fn GetAchievementUpdate() -> __il::Gc<crate::Oculus::Platform::Models::AchievementUpdate>;
            virtual(11) fn GetAppDownloadProgressResult() -> __il::Gc<crate::Oculus::Platform::Models::AppDownloadProgressResult>;
            virtual(12) fn GetAppDownloadResult() -> __il::Gc<crate::Oculus::Platform::Models::AppDownloadResult>;
            virtual(13) fn GetApplicationInviteList() -> __il::Gc<crate::Oculus::Platform::Models::ApplicationInviteList>;
            virtual(14) fn GetApplicationVersion() -> __il::Gc<crate::Oculus::Platform::Models::ApplicationVersion>;
            virtual(15) fn GetAssetDetails() -> __il::Gc<crate::Oculus::Platform::Models::AssetDetails>;
            virtual(16) fn GetAssetDetailsList() -> __il::Gc<crate::Oculus::Platform::Models::AssetDetailsList>;
            virtual(17) fn GetAssetFileDeleteResult() -> __il::Gc<crate::Oculus::Platform::Models::AssetFileDeleteResult>;
            virtual(18) fn GetAssetFileDownloadCancelResult() -> __il::Gc<crate::Oculus::Platform::Models::AssetFileDownloadCancelResult>;
            virtual(19) fn GetAssetFileDownloadResult() -> __il::Gc<crate::Oculus::Platform::Models::AssetFileDownloadResult>;
            virtual(20) fn GetAssetFileDownloadUpdate() -> __il::Gc<crate::Oculus::Platform::Models::AssetFileDownloadUpdate>;
            virtual(21) fn GetAvatarEditorResult() -> __il::Gc<crate::Oculus::Platform::Models::AvatarEditorResult>;
            virtual(22) fn GetBlockedUserList() -> __il::Gc<crate::Oculus::Platform::Models::BlockedUserList>;
            virtual(23) fn GetChallenge() -> __il::Gc<crate::Oculus::Platform::Models::Challenge>;
            virtual(24) fn GetChallengeEntryList() -> __il::Gc<crate::Oculus::Platform::Models::ChallengeEntryList>;
            virtual(25) fn GetChallengeList() -> __il::Gc<crate::Oculus::Platform::Models::ChallengeList>;
            virtual(27) fn GetCowatchViewerList() -> __il::Gc<crate::Oculus::Platform::Models::CowatchViewerList>;
            virtual(28) fn GetCowatchViewerUpdate() -> __il::Gc<crate::Oculus::Platform::Models::CowatchViewerUpdate>;
            virtual(26) fn GetCowatchingState() -> __il::Gc<crate::Oculus::Platform::Models::CowatchingState>;
            virtual(29) fn GetDestinationList() -> __il::Gc<crate::Oculus::Platform::Models::DestinationList>;
            virtual(4) fn GetError() -> __il::Gc<crate::Oculus::Platform::Models::Error>;
            virtual(30) fn GetGroupPresenceJoinIntent() -> __il::Gc<crate::Oculus::Platform::Models::GroupPresenceJoinIntent>;
            virtual(31) fn GetGroupPresenceLeaveIntent() -> __il::Gc<crate::Oculus::Platform::Models::GroupPresenceLeaveIntent>;
            virtual(5) fn GetHttpTransferUpdate() -> __il::Gc<crate::Oculus::Platform::Models::HttpTransferUpdate>;
            virtual(32) fn GetInstalledApplicationList() -> __il::Gc<crate::Oculus::Platform::Models::InstalledApplicationList>;
            virtual(33) fn GetInvitePanelResultInfo() -> __il::Gc<crate::Oculus::Platform::Models::InvitePanelResultInfo>;
            virtual(34) fn GetLaunchBlockFlowResult() -> __il::Gc<crate::Oculus::Platform::Models::LaunchBlockFlowResult>;
            virtual(35) fn GetLaunchFriendRequestFlowResult() -> __il::Gc<crate::Oculus::Platform::Models::LaunchFriendRequestFlowResult>;
            virtual(36) fn GetLaunchInvitePanelFlowResult() -> __il::Gc<crate::Oculus::Platform::Models::LaunchInvitePanelFlowResult>;
            virtual(37) fn GetLaunchReportFlowResult() -> __il::Gc<crate::Oculus::Platform::Models::LaunchReportFlowResult>;
            virtual(38) fn GetLaunchUnblockFlowResult() -> __il::Gc<crate::Oculus::Platform::Models::LaunchUnblockFlowResult>;
            virtual(39) fn GetLeaderboardDidUpdate() -> bool;
            virtual(40) fn GetLeaderboardEntryList() -> __il::Gc<crate::Oculus::Platform::Models::LeaderboardEntryList>;
            virtual(41) fn GetLeaderboardList() -> __il::Gc<crate::Oculus::Platform::Models::LeaderboardList>;
            virtual(42) fn GetLinkedAccountList() -> __il::Gc<crate::Oculus::Platform::Models::LinkedAccountList>;
            virtual(43) fn GetLivestreamingApplicationStatus() -> __il::Gc<crate::Oculus::Platform::Models::LivestreamingApplicationStatus>;
            virtual(44) fn GetLivestreamingStartResult() -> __il::Gc<crate::Oculus::Platform::Models::LivestreamingStartResult>;
            virtual(45) fn GetLivestreamingStatus() -> __il::Gc<crate::Oculus::Platform::Models::LivestreamingStatus>;
            virtual(46) fn GetLivestreamingVideoStats() -> __il::Gc<crate::Oculus::Platform::Models::LivestreamingVideoStats>;
            virtual(47) fn GetMicrophoneAvailabilityState() -> __il::Gc<crate::Oculus::Platform::Models::MicrophoneAvailabilityState>;
            virtual(48) fn GetNetSyncConnection() -> __il::Gc<crate::Oculus::Platform::Models::NetSyncConnection>;
            virtual(49) fn GetNetSyncSessionList() -> __il::Gc<crate::Oculus::Platform::Models::NetSyncSessionList>;
            virtual(50) fn GetNetSyncSessionsChangedNotification() -> __il::Gc<crate::Oculus::Platform::Models::NetSyncSessionsChangedNotification>;
            virtual(51) fn GetNetSyncSetSessionPropertyResult() -> __il::Gc<crate::Oculus::Platform::Models::NetSyncSetSessionPropertyResult>;
            virtual(52) fn GetNetSyncVoipAttenuationValueList() -> __il::Gc<crate::Oculus::Platform::Models::NetSyncVoipAttenuationValueList>;
            virtual(53) fn GetOrgScopedID() -> __il::Gc<crate::Oculus::Platform::Models::OrgScopedID>;
            virtual(54) fn GetParty() -> __il::Gc<crate::Oculus::Platform::Models::Party>;
            virtual(55) fn GetPartyID() -> __il::Gc<crate::Oculus::Platform::Models::PartyID>;
            virtual(56) fn GetPartyUpdateNotification() -> __il::Gc<crate::Oculus::Platform::Models::PartyUpdateNotification>;
            virtual(57) fn GetPidList() -> __il::Gc<crate::Oculus::Platform::Models::PidList>;
            virtual(6) fn GetPlatformInitialize() -> __il::Gc<crate::Oculus::Platform::Models::PlatformInitialize>;
            virtual(58) fn GetProductList() -> __il::Gc<crate::Oculus::Platform::Models::ProductList>;
            virtual(59) fn GetPurchase() -> __il::Gc<crate::Oculus::Platform::Models::Purchase>;
            virtual(60) fn GetPurchaseList() -> __il::Gc<crate::Oculus::Platform::Models::PurchaseList>;
            virtual(61) fn GetPushNotificationResult() -> __il::Gc<crate::Oculus::Platform::Models::PushNotificationResult>;
            virtual(62) fn GetRejoinDialogResult() -> __il::Gc<crate::Oculus::Platform::Models::RejoinDialogResult>;
            virtual(63) fn GetSdkAccountList() -> __il::Gc<crate::Oculus::Platform::Models::SdkAccountList>;
            virtual(64) fn GetSendInvitesResult() -> __il::Gc<crate::Oculus::Platform::Models::SendInvitesResult>;
            virtual(65) fn GetShareMediaResult() -> __il::Gc<crate::Oculus::Platform::Models::ShareMediaResult>;
            virtual(66) fn GetString() -> __il::Gc<__il::Il2CppString>;
            virtual(67) fn GetSystemVoipState() -> __il::Gc<crate::Oculus::Platform::Models::SystemVoipState>;
            virtual(68) fn GetUser() -> __il::Gc<crate::Oculus::Platform::Models::User>;
            virtual(69) fn GetUserAccountAgeCategory() -> __il::Gc<crate::Oculus::Platform::Models::UserAccountAgeCategory>;
            virtual(70) fn GetUserCapabilityList() -> __il::Gc<crate::Oculus::Platform::Models::UserCapabilityList>;
            virtual(71) fn GetUserList() -> __il::Gc<crate::Oculus::Platform::Models::UserList>;
            virtual(72) fn GetUserProof() -> __il::Gc<crate::Oculus::Platform::Models::UserProof>;
            virtual(73) fn GetUserReportID() -> __il::Gc<crate::Oculus::Platform::Models::UserReportID>;
            ctor fn New(c_message: crate::System::IntPtr);
            static fn ParseMessageHandle(messageHandle: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Message>;
            static fn PopMessage() -> __il::Gc<crate::Oculus::Platform::Message>;
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
            static fn get_HandleExtraMessageTypes() -> __il::Gc<crate::Oculus::Platform::Message_ExtraMessageTypesHandler>;
            inst fn get_IsError() -> bool;
            inst fn get_RequestID() -> u64;
            inst fn get_Type() -> crate::Oculus::Platform::Message_MessageType;
            static fn set_HandleExtraMessageTypes(value: __il::Gc<crate::Oculus::Platform::Message_ExtraMessageTypesHandler>);
        }
    }
}
#[cfg(feature = "cordl_class_Oculus+Platform+Message+Callback")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Message/Callback", feature = "Oculus+Platform+Message+Callback")]
    class Message_Callback: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(message: __il::Gc<crate::Oculus::Platform::Message>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(message: __il::Gc<crate::Oculus::Platform::Message>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Oculus+Platform+Message+ExtraMessageTypesHandler")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Message/ExtraMessageTypesHandler", feature = "Oculus+Platform+Message+ExtraMessageTypesHandler")]
    class Message_ExtraMessageTypesHandler: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(messageHandle: crate::System::IntPtr, message_type: crate::Oculus::Platform::Message_MessageType, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<crate::Oculus::Platform::Message>;
            virtual(13) fn Invoke(messageHandle: crate::System::IntPtr, message_type: crate::Oculus::Platform::Message_MessageType) -> __il::Gc<crate::Oculus::Platform::Message>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Oculus+Platform+Message+MessageType")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Message/MessageType")]
    enum Message_MessageType: u32 {
        AbuseReport_ReportRequestHandled = 1267661958u32,
        Achievements_AddCount = 65495601u32,
        Achievements_AddFields = 346693929u32,
        Achievements_GetAllDefinitions = 64177549u32,
        Achievements_GetAllProgress = 1335877149u32,
        Achievements_GetDefinitionsByName = 1653670332u32,
        Achievements_GetNextAchievementDefinitionArrayPage = 712888917u32,
        Achievements_GetNextAchievementProgressArrayPage = 792913703u32,
        Achievements_GetProgressByName = 354837425u32,
        Achievements_Unlock = 1497156573u32,
        ApplicationLifecycle_GetRegisteredPIDs = 82169698u32,
        ApplicationLifecycle_GetSessionKey = 984570141u32,
        ApplicationLifecycle_RegisterSessionKey = 1303818232u32,
        Application_CancelAppDownload = 2082496734u32,
        Application_CheckAppDownloadProgress = 1429514532u32,
        Application_GetVersion = 1751583246u32,
        Application_InstallAppUpdateAndRelaunch = 343960453u32,
        Application_LaunchOtherApp = 1424151032u32,
        Application_StartAppDownload = 1157365870u32,
        AssetFile_Delete = 1834842246u32,
        AssetFile_DeleteById = 1525206354u32,
        AssetFile_DeleteByName = 1108001231u32,
        AssetFile_Download = 289710021u32,
        AssetFile_DownloadById = 755009938u32,
        AssetFile_DownloadByName = 1664536314u32,
        AssetFile_DownloadCancel = 134927303u32,
        AssetFile_DownloadCancelById = 1365611796u32,
        AssetFile_DownloadCancelByName = 1147858170u32,
        AssetFile_GetList = 1258057588u32,
        AssetFile_Status = 47394656u32,
        AssetFile_StatusById = 1570069816u32,
        AssetFile_StatusByName = 1104140880u32,
        Avatar_LaunchAvatarEditor = 99737939u32,
        Challenges_Create = 1750718017u32,
        Challenges_DeclineInvite = 1452177088u32,
        Challenges_Delete = 642287050u32,
        Challenges_Get = 2002276083u32,
        Challenges_GetEntries = 303739999u32,
        Challenges_GetEntriesAfterRank = 143202943u32,
        Challenges_GetEntriesByIds = 828705244u32,
        Challenges_GetList = 1126581078u32,
        Challenges_GetNextChallenges = 1534894518u32,
        Challenges_GetNextEntries = 2135728326u32,
        Challenges_GetPreviousChallenges = 246678541u32,
        Challenges_GetPreviousEntries = 2026439792u32,
        Challenges_Join = 556040297u32,
        Challenges_Leave = 694228709u32,
        Challenges_UpdateInfo = 292929120u32,
        Cowatching_GetNextCowatchViewerArrayPage = 490748210u32,
        Cowatching_GetPresenterData = 1233536821u32,
        Cowatching_GetViewersData = 1557635663u32,
        Cowatching_IsInSession = 1696286852u32,
        Cowatching_JoinSession = 1669899604u32,
        Cowatching_LaunchInviteDialog = 580072087u32,
        Cowatching_LeaveSession = 1017005773u32,
        Cowatching_RequestToPresent = 2138684586u32,
        Cowatching_ResignFromPresenting = 1263124994u32,
        Cowatching_SetPresenterData = 1830586630u32,
        Cowatching_SetViewerData = 1021044774u32,
        DeviceApplicationIntegrity_GetIntegrityToken = 846310362u32,
        Entitlement_GetIsViewerEntitled = 409688241u32,
        GroupPresence_Clear = 1839897795u32,
        GroupPresence_GetInvitableUsers = 592167921u32,
        GroupPresence_GetNextApplicationInviteArrayPage = 83411186u32,
        GroupPresence_GetSentInvites = 136710833u32,
        GroupPresence_LaunchInvitePanel = 262066079u32,
        GroupPresence_LaunchMultiplayerErrorDialog = 693481252u32,
        GroupPresence_LaunchRejoinDialog = 360121199u32,
        GroupPresence_LaunchRosterPanel = 896698498u32,
        GroupPresence_SendInvites = 231461732u32,
        GroupPresence_Set = 1734302756u32,
        GroupPresence_SetDeeplinkMessageOverride = 1377492749u32,
        GroupPresence_SetDestination = 1281042058u32,
        GroupPresence_SetIsJoinable = 714018901u32,
        GroupPresence_SetLobbySession = 1224693182u32,
        GroupPresence_SetMatchSession = 827098296u32,
        IAP_ConsumePurchase = 532378329u32,
        IAP_GetNextProductArrayPage = 467225263u32,
        IAP_GetNextPurchaseArrayPage = 1196886677u32,
        IAP_GetProductsBySKU = 2124073717u32,
        IAP_GetViewerPurchases = 974095385u32,
        IAP_GetViewerPurchasesDurableCache = 1666817579u32,
        IAP_LaunchCheckoutFlow = 1067126029u32,
        LanguagePack_GetCurrent = 529592533u32,
        LanguagePack_SetCurrent = 1531952096u32,
        Leaderboard_Get = 1792298744u32,
        Leaderboard_GetEntries = 1572030284u32,
        Leaderboard_GetEntriesAfterRank = 406293487u32,
        Leaderboard_GetEntriesByIds = 962624508u32,
        Leaderboard_GetNextEntries = 1310751961u32,
        Leaderboard_GetNextLeaderboardArrayPage = 905344667u32,
        Leaderboard_GetPreviousEntries = 1224858304u32,
        Leaderboard_WriteEntry = 293587198u32,
        Leaderboard_WriteEntryWithSupplementaryMetric = 1925616378u32,
        Media_ShareToFacebook = 14912239u32,
        Notification_AbuseReport_ReportButtonPressed = 608644972u32,
        Notification_ApplicationLifecycle_LaunchIntentChanged = 78859427u32,
        Notification_AssetFile_DownloadUpdate = 803015885u32,
        Notification_Cowatching_ApiNotReady = 1711880577u32,
        Notification_Cowatching_ApiReady = 160786067u32,
        Notification_Cowatching_InSessionChanged = 234434835u32,
        Notification_Cowatching_Initialized = 1960397043u32,
        Notification_Cowatching_PresenterDataChanged = 1309118190u32,
        Notification_Cowatching_SessionStarted = 1931580316u32,
        Notification_Cowatching_SessionStopped = 1239866362u32,
        Notification_Cowatching_ViewersDataChanged = 1760752127u32,
        Notification_GroupPresence_InvitationsSent = 1738179766u32,
        Notification_GroupPresence_JoinIntentReceived = 2000194038u32,
        Notification_GroupPresence_LeaveIntentReceived = 1194846749u32,
        Notification_HTTP_Transfer = 2111073839u32,
        Notification_Livestreaming_StatusChange = 575101294u32,
        Notification_MarkAsRead = 1903319523u32,
        Notification_NetSync_ConnectionStatusChanged = 120882378u32,
        Notification_NetSync_SessionsChanged = 947814198u32,
        Notification_Party_PartyUpdate = 487688882u32,
        Notification_Voip_MicrophoneAvailabilityStateUpdate = 1042336599u32,
        Notification_Voip_SystemVoipState = 1490179237u32,
        Notification_Vrcamera_GetDataChannelMessageUpdate = 1860498236u32,
        Notification_Vrcamera_GetSurfaceUpdate = 938610820u32,
        Party_GetCurrent = 1200830304u32,
        Platform_InitializeAndroidAsynchronous = 450037684u32,
        Platform_InitializeStandaloneOculus = 1375260172u32,
        Platform_InitializeWindowsAsynchronous = 1839708815u32,
        Platform_InitializeWithAccessToken = 896085803u32,
        PushNotification_Register = 1715112799u32,
        RichPresence_Clear = 1471632051u32,
        RichPresence_GetDestinations = 1483681044u32,
        RichPresence_GetNextDestinationArrayPage = 1731624773u32,
        RichPresence_Set = 1007973641u32,
        Unknown = 0u32,
        UserAgeCategory_Get = 567009472u32,
        UserAgeCategory_Report = 776853718u32,
        User_Get = 1808768583u32,
        User_GetAccessToken = 111696574u32,
        User_GetBlockedUsers = 2099254614u32,
        User_GetLinkedAccounts = 1469314134u32,
        User_GetLoggedInUser = 1131361373u32,
        User_GetLoggedInUserFriends = 1484532365u32,
        User_GetLoggedInUserManagedInfo = 1891252974u32,
        User_GetNextBlockedUserArrayPage = 2083192267u32,
        User_GetNextUserArrayPage = 645723971u32,
        User_GetNextUserCapabilityArrayPage = 587854745u32,
        User_GetOrgScopedID = 418426907u32,
        User_GetSdkAccounts = 1733454467u32,
        User_GetUserProof = 578880643u32,
        User_LaunchBlockFlow = 1876305192u32,
        User_LaunchFriendRequestFlow = 151303576u32,
        User_LaunchUnblockFlow = 346172055u32,
        Voip_GetMicrophoneAvailability = 1951195973u32,
        Voip_SetSystemVoipSuppressed = 1161808298u32,
    }
}
