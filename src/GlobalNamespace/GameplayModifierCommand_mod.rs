use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayModifierCommand")]
cordl_type! {
    #[il2cpp("", "GameplayModifierCommand", feature = "GameplayModifierCommand")]
    class GameplayModifierCommand: crate::GlobalNamespace::ConsoleCommandBase {
        fields {
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _modifierName: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<__il::Gc<__il::Il2CppString>>>,
            pub _set: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<bool>>,
        }
        methods {
            virtual(9) fn ExecuteAsync(messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn GetGameplayModifierString() -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn PrintModifierState(modifierName: __il::Gc<__il::Il2CppString>, messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>);
            inst fn SetModifierState(modifierName: __il::Gc<__il::Il2CppString>, state: bool, messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>) -> bool;
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_commandName() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_description() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
