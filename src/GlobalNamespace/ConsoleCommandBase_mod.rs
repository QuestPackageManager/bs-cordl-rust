use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ConsoleCommandBase")]
cordl_type! {
    #[il2cpp("", "ConsoleCommandBase", feature = "ConsoleCommandBase")]
    class ConsoleCommandBase: __il::Il2CppObject, contract = ConsoleCommandBase_Methods {
        implements {
            crate::System::IComparable_1<__il::Gc<crate::GlobalNamespace::ConsoleCommandBase>>,
        }
        fields {
            pub _console: __il::Gc<crate::GlobalNamespace::TerminalController>,
            pub _argumentsText: __il::Gc<__il::Il2CppString>,
            pub _fullDescriptionText: __il::Gc<__il::Il2CppString>,
            pub _arguments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::ArgumentBase>>>,
            pub _unknownArguments: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn AreArgumentsValid(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>) -> bool;
            inst fn CompareTo(other: __il::Gc<crate::GlobalNamespace::ConsoleCommandBase>) -> i32;
            inst fn ExecuteAsync_Il2CppArray_List_1_0(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>> = "ExecuteAsync";
            abstract(9) fn ExecuteAsync_List_1_1(messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>> = "ExecuteAsync";
            inst fn GenerateDescriptions();
            inst fn GetAllArgumentFields(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::FieldInfo>>>;
            inst fn GetArguments() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::ArgumentBase>>>;
            inst fn GetArgumentsText() -> __il::Gc<__il::Il2CppString>;
            inst fn GetFullDescription() -> __il::Gc<__il::Il2CppString>;
            inst fn GetInvalidArgumentMessage(missingArguments: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::ArgumentBase>>>, messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>);
            virtual(6) fn Initialize();
            ctor fn New();
            inst fn ParseMatchedArguments(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::ArgumentBase>>>;
            inst fn ParseUnmatchedArguments(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, matchedArguments: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::ArgumentBase>>>, messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>, parseOnlyRequired: bool) -> bool;
            virtual(10) fn Reset();
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_AllowsUnknownArguments() -> bool;
            inst fn get_arguments() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::ArgumentBase>>>;
            abstract(7) fn get_commandName() -> __il::Gc<__il::Il2CppString>;
            abstract(8) fn get_description() -> __il::Gc<__il::Il2CppString>;
            inst fn get_unknownArguments() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
        }
    }
}
