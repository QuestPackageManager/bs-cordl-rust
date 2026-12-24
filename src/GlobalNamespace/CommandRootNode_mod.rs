use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CommandRootNode")]
cordl_type! {
    #[il2cpp("", "CommandRootNode", feature = "CommandRootNode")]
    class CommandRootNode: __il::Il2CppObject {
        fields {
            pub nodes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Il2CppChar, __il::Gc<crate::GlobalNamespace::CommandNode>>>,
        }
        methods {
            inst fn FindAutocompleteNodes(input: __il::Gc<__il::Il2CppString>, exact: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::CommandNode>>>;
            inst fn IntegrateCommand(newCommand: __il::Gc<crate::GlobalNamespace::ConsoleCommandBase>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
