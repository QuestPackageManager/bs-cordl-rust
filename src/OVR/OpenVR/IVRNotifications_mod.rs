use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRNotifications")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRNotifications", feature = "OVR+OpenVR+IVRNotifications")]
    struct IVRNotifications {
        fields {
            pub CreateNotification: __il::Gc<crate::OVR::OpenVR::IVRNotifications__CreateNotification>,
            pub RemoveNotification: __il::Gc<crate::OVR::OpenVR::IVRNotifications__RemoveNotification>,
        }
        types {
            #[cfg(feature = "OVR+OpenVR+IVRNotifications+_CreateNotification")]
            pub _CreateNotification = crate::OVR::OpenVR::IVRNotifications__CreateNotification;
            #[cfg(feature = "OVR+OpenVR+IVRNotifications+_RemoveNotification")]
            pub _RemoveNotification = crate::OVR::OpenVR::IVRNotifications__RemoveNotification;
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRNotifications+_CreateNotification")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRNotifications/_CreateNotification", feature = "OVR+OpenVR+IVRNotifications+_CreateNotification")]
    class IVRNotifications__CreateNotification: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, ulUserValue: u64, _cordl_type: crate::OVR::OpenVR::EVRNotificationType, pchText: __il::Gc<__il::Il2CppString>, style: crate::OVR::OpenVR::EVRNotificationStyle, pImage: __il::ByRefMut<crate::OVR::OpenVR::NotificationBitmap_t>, pNotificationId: __il::ByRefMut<u32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pImage: __il::ByRefMut<crate::OVR::OpenVR::NotificationBitmap_t>, pNotificationId: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRNotificationError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, ulUserValue: u64, _cordl_type: crate::OVR::OpenVR::EVRNotificationType, pchText: __il::Gc<__il::Il2CppString>, style: crate::OVR::OpenVR::EVRNotificationStyle, pImage: __il::ByRefMut<crate::OVR::OpenVR::NotificationBitmap_t>, pNotificationId: __il::ByRefMut<u32>) -> crate::OVR::OpenVR::EVRNotificationError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRNotifications+_RemoveNotification")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRNotifications/_RemoveNotification", feature = "OVR+OpenVR+IVRNotifications+_RemoveNotification")]
    class IVRNotifications__RemoveNotification: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(notificationId: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRNotificationError;
            virtual(13) fn Invoke(notificationId: u32) -> crate::OVR::OpenVR::EVRNotificationError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
