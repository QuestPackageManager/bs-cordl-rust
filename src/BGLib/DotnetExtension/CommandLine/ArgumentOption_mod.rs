use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+DotnetExtension+CommandLine+ArgumentOption")]
cordl_type! {
    #[il2cpp("BGLib.DotnetExtension.CommandLine", "ArgumentOption", feature = "BGLib+DotnetExtension+CommandLine+ArgumentOption")]
    struct ArgumentOption {
        implements {
            crate::System::IEquatable_1<crate::BGLib::DotnetExtension::CommandLine::ArgumentOption>,
        }
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub identifiers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub hint: __il::Gc<__il::Il2CppString>,
            pub _cordl_type: crate::BGLib::DotnetExtension::CommandLine::ArgumentType,
        }
        methods {
            inst fn Equals_ArgumentOption0(other: crate::BGLib::DotnetExtension::CommandLine::ArgumentOption) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn ToDestinationArguments(commandLineArguments: crate::BGLib::DotnetExtension::CommandLine::CommandLineParserResult) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn ValidateArgumentValue(value: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, hint: __il::Gc<__il::Il2CppString>, _cordl_type: crate::BGLib::DotnetExtension::CommandLine::ArgumentType, identifiers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
            inst fn get_expectsValue() -> bool;
            inst fn get_required() -> bool;
        }
    }
}
