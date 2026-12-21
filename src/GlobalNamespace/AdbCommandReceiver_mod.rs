use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AdbCommandReceiver")]
cordl_type! {
    #[il2cpp("", "AdbCommandReceiver", feature = "AdbCommandReceiver")]
    class AdbCommandReceiver: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
            crate::Zenject::IInitializable,
        }
        fields {
            pub _terminalController: __il::Gc<crate::GlobalNamespace::TerminalController>,
            pub _receiver: __il::Gc<crate::UnityEngine::AndroidJavaObject>,
            pub _intentFilter: __il::Gc<crate::UnityEngine::AndroidJavaObject>,
            pub _context: __il::Gc<crate::UnityEngine::AndroidJavaObject>,
            pub _callbackProxy: __il::Gc<crate::GlobalNamespace::AdbCommandReceiver_CallbackProxy>,
        }
        consts {
            kCallbackInterface: &'static str = "com.beatgames.beatsaber.terminal.TerminalBroadcastReceiver$Callback";
            kIntentAction: &'static str = "com.beatgames.beatsaber.ACTION_CMD";
            kReceiverClass: &'static str = "com.beatgames.beatsaber.terminal.TerminalBroadcastReceiver";
        }
        types {
            #[cfg(feature = "AdbCommandReceiver+CallbackProxy")]
            pub CallbackProxy = crate::GlobalNamespace::AdbCommandReceiver_CallbackProxy;
        }
        methods {
            inst fn Dispose();
            inst fn Initialize();
            ctor fn New();
            inst fn OnCommandReceived(cmd: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_AdbCommandReceiver+CallbackProxy")]
cordl_type! {
    #[il2cpp("", "AdbCommandReceiver/CallbackProxy", feature = "AdbCommandReceiver+CallbackProxy")]
    class AdbCommandReceiver_CallbackProxy: crate::UnityEngine::AndroidJavaProxy {
        fields {
            pub _onCommandReceived: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            ctor fn New(onCommandReceived: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor(onCommandReceived: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>) = ".ctor";
            inst fn onCommandReceived(cmd: __il::Gc<__il::Il2CppString>);
        }
    }
}
