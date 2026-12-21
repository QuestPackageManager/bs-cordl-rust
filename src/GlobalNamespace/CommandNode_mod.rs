use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CommandNode")]
cordl_type! {
    #[il2cpp("", "CommandNode", feature = "CommandNode")]
    class CommandNode: __il::Il2CppObject {
        fields {
            pub argumentsMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::ArgumentBase>>>,
            pub arguments: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub nodes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::CommandNode>>>,
            pub text: __il::Gc<__il::Il2CppString>,
            pub isCommand: bool,
        }
        methods {
            inst fn FindAutocompleteArgumentNames(inputArgumentName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn FindAutocompleteArgumentValues(inputArgumentName: __il::Gc<__il::Il2CppString>, inputArgumentValue: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn FindAutocompleteNodes(input: __il::Gc<__il::Il2CppString>, exact: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::CommandNode>>>;
            inst fn IntegrateCommand(newCommand: __il::Gc<crate::GlobalNamespace::ConsoleCommandBase>);
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
