use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ConnectionErrorDialogViewController")]
cordl_type! {
    #[il2cpp("", "ConnectionErrorDialogViewController", feature = "ConnectionErrorDialogViewController")]
    class ConnectionErrorDialogViewController: crate::GlobalNamespace::SimpleDialogPromptViewController, marker = UnityObject {
        consts {
            kTitleClientDisconnectedLocalizationKey: &'static str = "TITLE_CLIENT_DISCONNECTED";
        }
        methods {
            inst fn Init(reason: crate::GlobalNamespace::DisconnectedReason, buttonAction: __il::Gc<crate::System::Action>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
