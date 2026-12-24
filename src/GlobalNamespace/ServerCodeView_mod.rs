use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ServerCodeView")]
cordl_type! {
    #[il2cpp("", "ServerCodeView", feature = "ServerCodeView")]
    class ServerCodeView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _serverCodeText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _button: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
            pub _serverCode: __il::Gc<__il::Il2CppString>,
            pub _codeIsShown: bool,
        }
        methods {
            inst fn HandleShowServerCodeButtonPressed();
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn RefreshText(showCode: bool);
            inst fn SetCode(serverCode: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
        }
    }
}
