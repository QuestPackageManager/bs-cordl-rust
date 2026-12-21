use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+DotnetExtension+CommandLine+CommandLineParserResult")]
cordl_type! {
    #[il2cpp("BGLib.DotnetExtension.CommandLine", "CommandLineParserResult", feature = "BGLib+DotnetExtension+CommandLine+CommandLineParserResult")]
    struct CommandLineParserResult {
        fields {
            pub applicationPath: __il::Gc<__il::Il2CppString>,
            pub _parsed: __il::Gc<crate::System::Collections::Generic::IReadOnlyDictionary_2<crate::BGLib::DotnetExtension::CommandLine::ArgumentOption, __il::Gc<__il::Il2CppString>>>,
            pub unexpectedArguments: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn Contains_ArgumentOption0(option: crate::BGLib::DotnetExtension::CommandLine::ArgumentOption) -> bool = "Contains";
            inst fn Contains_Il2CppString1(identifier: __il::Gc<__il::Il2CppString>) -> bool = "Contains";
            inst fn GetValueOrDefault(option: crate::BGLib::DotnetExtension::CommandLine::ArgumentOption) -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(applicationPath: __il::Gc<__il::Il2CppString>, parsed: __il::Gc<crate::System::Collections::Generic::IReadOnlyDictionary_2<crate::BGLib::DotnetExtension::CommandLine::ArgumentOption, __il::Gc<__il::Il2CppString>>>, unexpectedArguments: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>) = ".ctor";
            inst fn get_Item_ArgumentOption0(option: crate::BGLib::DotnetExtension::CommandLine::ArgumentOption) -> __il::Gc<__il::Il2CppString> = "get_Item";
            inst fn get_Item_Il2CppString1(identifier: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "get_Item";
        }
    }
}
