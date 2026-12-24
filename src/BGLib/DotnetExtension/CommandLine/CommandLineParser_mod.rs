use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+DotnetExtension+CommandLine+CommandLineParser")]
cordl_type! {
    #[il2cpp("BGLib.DotnetExtension.CommandLine", "CommandLineParser", feature = "BGLib+DotnetExtension+CommandLine+CommandLineParser")]
    class CommandLineParser: __il::Il2CppObject {
        consts {
            kArgumentIdentifierPattern: &'static str = "^(?>\\w|-|_)+$";
        }
        methods {
            static fn AddParsedOption(parsedOption: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::BGLib::DotnetExtension::CommandLine::ArgumentOption, __il::Gc<__il::Il2CppString>>>, option: crate::BGLib::DotnetExtension::CommandLine::ArgumentOption, value: __il::Gc<__il::Il2CppString>);
            static fn GenerateHint(options: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::BGLib::DotnetExtension::CommandLine::ArgumentOption>>) -> __il::Gc<__il::Il2CppString>;
            static fn GenerateOptionsMap(options: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::BGLib::DotnetExtension::CommandLine::ArgumentOption>>, argumentIdentifierRegex: __il::Gc<crate::System::Text::RegularExpressions::Regex>) -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::BGLib::DotnetExtension::CommandLine::ArgumentOption>>;
            static fn GetCommandLineArgs() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn NormalizeCommandLineArgs(environmentCommandLines: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn ParseArgs(args: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>, startIndex: i32, requiredOptions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::BGLib::DotnetExtension::CommandLine::ArgumentOption>>, optionsMap: __il::Gc<crate::System::Collections::Generic::IReadOnlyDictionary_2<__il::Gc<__il::Il2CppString>, crate::BGLib::DotnetExtension::CommandLine::ArgumentOption>>, parsedOption: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::BGLib::DotnetExtension::CommandLine::ArgumentOption, __il::Gc<__il::Il2CppString>>>>, ignored: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>>);
            static fn ParseCommandLine(args: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>, options: __il::Gc<__il::Il2CppArray<crate::BGLib::DotnetExtension::CommandLine::ArgumentOption>>) -> crate::BGLib::DotnetExtension::CommandLine::CommandLineParserResult;
            static fn ParseEnvironmentCommandLine(options: __il::Gc<__il::Il2CppArray<crate::BGLib::DotnetExtension::CommandLine::ArgumentOption>>) -> crate::BGLib::DotnetExtension::CommandLine::CommandLineParserResult;
            static fn SelectRequiredOptions(options: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::BGLib::DotnetExtension::CommandLine::ArgumentOption>>) -> __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::BGLib::DotnetExtension::CommandLine::ArgumentOption>>;
            static fn TokenizeCommandLine(commandLine: __il::Gc<__il::Il2CppString>, isSeparator: __il::Gc<crate::System::Func_2<__il::Il2CppChar, bool>>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            static fn _TokenizeCommandLine_g__Flush_3_0(currentString: __il::Gc<crate::System::Text::StringBuilder>, output: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>, shouldFlushEmptyString: bool) = "<TokenizeCommandLine>g__Flush|3_0";
        }
    }
}
