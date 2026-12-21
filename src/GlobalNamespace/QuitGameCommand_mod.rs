use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_QuitGameCommand")]
cordl_type! {
    #[il2cpp("", "QuitGameCommand", feature = "QuitGameCommand")]
    class QuitGameCommand: crate::GlobalNamespace::ConsoleCommandBase {
        fields {
            pub _terminal: __il::Gc<crate::GlobalNamespace::TerminalController>,
        }
        methods {
            virtual(9) fn ExecuteAsync(messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_commandName() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_description() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
