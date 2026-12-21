use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SendMouseEvents")]
cordl_type! {
    #[il2cpp("UnityEngine", "SendMouseEvents", feature = "UnityEngine+SendMouseEvents")]
    class SendMouseEvents: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+SendMouseEvents+HitInfo")]
            pub HitInfo = crate::UnityEngine::SendMouseEvents_HitInfo;
        }
        methods {
            static fn DoSendMouseEvents(skipRTCameras: i32);
            static fn SendEvents(i: i32, hit: crate::UnityEngine::SendMouseEvents_HitInfo);
            static fn SetMouseMoved();
            static fn UpdateMouse();
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+SendMouseEvents+HitInfo")]
cordl_type! {
    #[il2cpp("UnityEngine", "SendMouseEvents/HitInfo", feature = "UnityEngine+SendMouseEvents+HitInfo")]
    struct SendMouseEvents_HitInfo {
        fields {
            pub target: __il::Gc<crate::UnityEngine::GameObject>,
            pub camera: __il::Gc<crate::UnityEngine::Camera>,
        }
        methods {
            static fn Compare(lhs: crate::UnityEngine::SendMouseEvents_HitInfo, rhs: crate::UnityEngine::SendMouseEvents_HitInfo) -> bool;
            inst fn SendMessage(name: __il::Gc<__il::Il2CppString>);
            static fn op_Implicit(exists: crate::UnityEngine::SendMouseEvents_HitInfo) -> bool;
        }
    }
}
