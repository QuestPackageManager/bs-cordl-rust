use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CvarCommand_1")]
cordl_type! {
    #[il2cpp("", "CvarCommand`1", feature = "CvarCommand_1")]
    class CvarCommand_1<T>: crate::GlobalNamespace::ConsoleCommandBase, contract = CvarCommand_1_Methods {
        fields {
            pub _target: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<__il::Gc<__il::Il2CppString>>>,
            pub _value: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<T>>,
        }
        methods {
            virtual(9) fn ExecuteAsync(messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            virtual(6) fn Initialize();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_commandName() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_description() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
