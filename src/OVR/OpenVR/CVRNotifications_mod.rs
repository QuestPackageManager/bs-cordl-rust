use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRNotifications")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRNotifications", feature = "OVR+OpenVR+CVRNotifications")]
    class CVRNotifications: __il::Il2CppObject {
        fields {
            pub FnTable: crate::OVR::OpenVR::IVRNotifications,
        }
        methods {
            inst fn CreateNotification(ulOverlayHandle: u64, ulUserValue: u64, _cordl_type: crate::OVR::OpenVR::EVRNotificationType, pchText: __il::Gc<__il::Il2CppString>, style: crate::OVR::OpenVR::EVRNotificationStyle, pImage: __il::ByRefMut<crate::OVR::OpenVR::NotificationBitmap_t>, pNotificationId: __il::ByRefMut<u32>) -> crate::OVR::OpenVR::EVRNotificationError;
            ctor fn New(pInterface: crate::System::IntPtr);
            inst fn RemoveNotification(notificationId: u32) -> crate::OVR::OpenVR::EVRNotificationError;
            inst fn _ctor(pInterface: crate::System::IntPtr) = ".ctor";
        }
    }
}
