use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AlertViewHUD")]
cordl_type! {
    #[il2cpp("", "AlertViewHUD", feature = "AlertViewHUD")]
    class AlertViewHUD: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _hideAfterSec: i32,
            pub _centerInCamera: bool,
            pub _panel: __il::Gc<crate::UnityEngine::GameObject>,
            pub _warningIcon: __il::Gc<crate::UnityEngine::Sprite>,
            pub _errorIcon: __il::Gc<crate::UnityEngine::Sprite>,
            pub _infoIcon: __il::Gc<crate::UnityEngine::Sprite>,
            pub _messageTextField: __il::Gc<crate::UnityEngine::UI::Text>,
            pub _messageTypeTextField: __il::Gc<crate::UnityEngine::UI::Text>,
            pub _messageTypeIconField: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _centerEyeTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _initialTime: f32,
            pub _initialPosition: crate::UnityEngine::Vector3,
            pub _initialRotation: crate::UnityEngine::Quaternion,
            pub _speed: f32,
        }
        types {
            #[cfg(feature = "AlertViewHUD+MessageType")]
            pub MessageType = crate::GlobalNamespace::AlertViewHUD_MessageType;
        }
        methods {
            inst fn Awake();
            inst fn CalculateHideAfterMessage();
            inst fn ClearMessage();
            inst fn FollowCamera();
            inst fn Hide();
            ctor fn New();
            inst fn Post(message: __il::Gc<__il::Il2CppString>, _cordl_type: crate::GlobalNamespace::AlertViewHUD_MessageType);
            static fn PostMessage(message: __il::Gc<__il::Il2CppString>, messageType: crate::GlobalNamespace::AlertViewHUD_MessageType);
            inst fn Reset();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_CenterInCamera() -> bool;
            inst fn get_Hidden() -> bool;
            inst fn get_HideAfterSec() -> i32;
            static fn get_Instance() -> __il::Gc<crate::GlobalNamespace::AlertViewHUD>;
            inst fn set_CenterInCamera(value: bool);
            inst fn set_HideAfterSec(value: i32);
            static fn set_Instance(value: __il::Gc<crate::GlobalNamespace::AlertViewHUD>);
        }
    }
}
#[cfg(feature = "cordl_class_AlertViewHUD+MessageType")]
cordl_type! {
    #[il2cpp("", "AlertViewHUD/MessageType")]
    enum AlertViewHUD_MessageType: i32 {
        Error = 2i32,
        Info = 0i32,
        Warning = 1i32,
    }
}
