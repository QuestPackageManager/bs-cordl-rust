use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HelpConsoleCommand")]
cordl_type! {
    #[il2cpp("", "HelpConsoleCommand", feature = "HelpConsoleCommand")]
    class HelpConsoleCommand: crate::GlobalNamespace::ConsoleCommandBase {
        fields {
            pub _commandName: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            virtual(9) fn ExecuteAsync(messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn GetCommandUsage(commandName: __il::Gc<__il::Il2CppString>, messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>) -> bool;
            inst fn GetListOfCommands(messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>);
            static fn ListCommands(commands: __il::Gc<crate::System::Collections::Generic::IReadOnlyDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::ConsoleCommandBase>>>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_commandName() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_description() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
