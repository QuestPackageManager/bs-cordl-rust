use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BaseTerminalViewController")]
cordl_type! {
    #[il2cpp("", "BaseTerminalViewController", feature = "BaseTerminalViewController")]
    class BaseTerminalViewController: __il::Il2CppObject, contract = BaseTerminalViewController_Methods {
        implements {
            crate::System::IDisposable,
            crate::Zenject::IInitializable,
        }
        fields {
            pub _console: __il::Gc<crate::GlobalNamespace::TerminalController>,
            pub _commandHistory: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub _commandHistoryIndex: i32,
            pub _autocompleteResult: crate::GlobalNamespace::AutocompleteResult,
            pub _autocompleteIndex: i32,
        }
        methods {
            virtual(7) fn Dispose();
            inst fn ExecuteCommand(command: __il::Gc<__il::Il2CppString>);
            inst fn GetNextHistory() -> __il::Gc<__il::Il2CppString>;
            inst fn GetPrevHistory() -> __il::Gc<__il::Il2CppString>;
            inst fn HandleOnNewMessageToOutput(message: __il::Gc<__il::Il2CppString>, _cordl_type: crate::UnityEngine::LogType);
            virtual(6) fn Initialize();
            ctor fn New();
            abstract(8) fn PrintMessage_ConsoleMessage0(message: crate::GlobalNamespace::ConsoleMessage) = "PrintMessage";
            inst fn PrintMessage_Il2CppString_LogType1(message: __il::Gc<__il::Il2CppString>, _cordl_type: crate::UnityEngine::LogType) = "PrintMessage";
            inst fn ResetAutocompleteResult();
            inst fn TryAutocomplete(input: __il::Gc<__il::Il2CppString>, newInput: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, newAutocompleteInput: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
