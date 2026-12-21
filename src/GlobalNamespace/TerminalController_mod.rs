use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TerminalController")]
cordl_type! {
    #[il2cpp("", "TerminalController", feature = "TerminalController")]
    class TerminalController: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
            crate::Zenject::IInitializable,
            crate::Zenject::ITickable,
        }
        fields {
            pub onNewMessageToOutput: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::LogType>>,
            pub unityLogToConsole: bool,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _commands: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::ConsoleCommandBase>>>,
            pub _rootNode: __il::Gc<crate::GlobalNamespace::CommandRootNode>,
            pub _isDisposed: bool,
        }
        consts {
            kTerminalAssemblyPrefix: &'static str = "BeatSaber.Terminal";
        }
        methods {
            inst fn CheckCommand(command: __il::Gc<crate::GlobalNamespace::ConsoleCommandBase>);
            inst fn ClearCommandQueue();
            inst fn CommandNotFoundMessage(command: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::ConsoleMessage;
            inst fn DisplayMessage(message: crate::GlobalNamespace::ConsoleMessage);
            inst fn Dispose();
            inst fn FillDictOfCommands(commandInstances: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::ConsoleCommandBase>>>);
            inst fn FindAutocompleteNode(input: __il::Gc<__il::Il2CppString>, exact: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::CommandNode>>>;
            inst fn GenerateCommandTree(commandInstances: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::ConsoleCommandBase>>>);
            inst fn GetAllConsoleCommandInstances() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::ConsoleCommandBase>>>;
            inst fn GetCommand(commandName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::ConsoleCommandBase>;
            inst fn GetCommands() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::ConsoleCommandBase>>>;
            inst fn HandleLaunchParameters(commandsInput: __il::Gc<__il::Il2CppString>);
            static fn Init();
            inst fn Initialize();
            inst fn IsArgumentName(input: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn IsArgumentValue(input: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn IsCommandClass(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            ctor fn New();
            inst fn OnUnityLogMessageReceived(condition: __il::Gc<__il::Il2CppString>, stackTrace: __il::Gc<__il::Il2CppString>, _cordl_type: crate::UnityEngine::LogType);
            inst fn QueueNewInput(input: __il::Gc<__il::Il2CppString>);
            inst fn QueueNewInputFirst(input: __il::Gc<__il::Il2CppString>);
            inst fn StripExtraWhitespace(commandText: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn Tick();
            inst fn TryExecuteCommand(commandText: __il::Gc<__il::Il2CppString>, messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn TryExecuteCommands() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn TryFindAutocompleteText(input: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::AutocompleteResult;
            inst fn _ctor() = ".ctor";
        }
    }
}
