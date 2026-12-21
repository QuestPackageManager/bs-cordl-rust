use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RestartGameCommand")]
cordl_type! {
    #[il2cpp("", "RestartGameCommand", feature = "RestartGameCommand")]
    class RestartGameCommand: crate::GlobalNamespace::ConsoleCommandBase {
        fields {
            pub _menuTransitionsHelper: __il::Gc<crate::GlobalNamespace::MenuTransitionsHelper>,
            pub _terminalController: __il::Gc<crate::GlobalNamespace::TerminalController>,
            pub _barrier: __il::Gc<crate::System::Threading::Barrier>,
        }
        methods {
            virtual(9) fn ExecuteAsync(messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn GameRestarted(container: __il::Gc<crate::Zenject::DiContainer>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_commandName() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_description() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
