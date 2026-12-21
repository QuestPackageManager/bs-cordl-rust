use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DelayConsoleCommand")]
cordl_type! {
    #[il2cpp("", "DelayConsoleCommand", feature = "DelayConsoleCommand")]
    class DelayConsoleCommand: crate::GlobalNamespace::ConsoleCommandBase {
        fields {
            pub _coroutineStarter: __il::Gc<crate::GlobalNamespace::ICoroutineStarter>,
            pub _terminalController: __il::Gc<crate::GlobalNamespace::TerminalController>,
            pub _seconds: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<f32>>,
            pub _barrier: __il::Gc<crate::System::Threading::Barrier>,
        }
        methods {
            inst fn CoroutineControlsCommandLifecycle() -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(9) fn ExecuteAsync(messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_commandName() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_description() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
