use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TerminalExtensionMethods")]
cordl_type! {
    #[il2cpp("", "TerminalExtensionMethods", feature = "TerminalExtensionMethods")]
    class TerminalExtensionMethods: __il::Il2CppObject {
        methods {
            static fn AddArguments(node: __il::Gc<crate::GlobalNamespace::CommandNode>, cmdArguments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::ArgumentBase>>>) -> __il::Gc<crate::GlobalNamespace::CommandNode>;
            static fn ConvertToCommandNode(command: __il::Gc<crate::GlobalNamespace::ConsoleCommandBase>) -> __il::Gc<crate::GlobalNamespace::CommandNode>;
            static fn Duplicate(node: __il::Gc<crate::GlobalNamespace::CommandNode>) -> __il::Gc<crate::GlobalNamespace::CommandNode>;
            static fn ToConsoleMessage(message: __il::Gc<__il::Il2CppString>, _cordl_type: crate::UnityEngine::LogType) -> crate::GlobalNamespace::ConsoleMessage;
        }
    }
}
