use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GetEntitlementStatusConsoleCommand")]
cordl_type! {
    #[il2cpp("", "GetEntitlementStatusConsoleCommand", feature = "GetEntitlementStatusConsoleCommand")]
    class GetEntitlementStatusConsoleCommand: crate::GlobalNamespace::ConsoleCommandBase {
        fields {
            pub _entitlementModel: __il::Gc<crate::GlobalNamespace::IEntitlementModel>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _packId: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<__il::Gc<__il::Il2CppString>>>,
            pub _levelId: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<__il::Gc<__il::Il2CppString>>>,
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
