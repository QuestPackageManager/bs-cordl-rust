use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Cowatching")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Cowatching", feature = "Oculus+Platform+Cowatching")]
    class Cowatching: __il::Il2CppObject {
        methods {
            static fn GetNextCowatchViewerListPage(list: __il::Gc<crate::Oculus::Platform::Models::CowatchViewerList>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::CowatchViewerList>>>;
            static fn GetPresenterData() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<__il::Il2CppString>>>;
            static fn GetViewersData() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::CowatchViewerList>>>;
            static fn IsInSession() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::CowatchingState>>>;
            static fn JoinSession() -> __il::Gc<crate::Oculus::Platform::Request>;
            static fn LaunchInviteDialog() -> __il::Gc<crate::Oculus::Platform::Request>;
            static fn LeaveSession() -> __il::Gc<crate::Oculus::Platform::Request>;
            static fn RequestToPresent() -> __il::Gc<crate::Oculus::Platform::Request>;
            static fn ResignFromPresenting() -> __il::Gc<crate::Oculus::Platform::Request>;
            static fn SetApiNotReadyNotificationCallback(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<__il::Gc<__il::Il2CppString>>>);
            static fn SetApiReadyNotificationCallback(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<__il::Gc<__il::Il2CppString>>>);
            static fn SetInSessionChangedNotificationCallback(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<__il::Gc<crate::Oculus::Platform::Models::CowatchingState>>>);
            static fn SetInitializedNotificationCallback(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<__il::Gc<__il::Il2CppString>>>);
            static fn SetPresenterData(video_title: __il::Gc<__il::Il2CppString>, presenter_data: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::Request>;
            static fn SetPresenterDataChangedNotificationCallback(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<__il::Gc<__il::Il2CppString>>>);
            static fn SetSessionStartedNotificationCallback(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<__il::Gc<__il::Il2CppString>>>);
            static fn SetSessionStoppedNotificationCallback(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<__il::Gc<__il::Il2CppString>>>);
            static fn SetViewerData(viewer_data: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::Request>;
            static fn SetViewersDataChangedNotificationCallback(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<__il::Gc<crate::Oculus::Platform::Models::CowatchViewerUpdate>>>);
        }
    }
}
