use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+DotnetExtension+CommandLine+CommandLineParseException")]
cordl_type! {
    #[il2cpp("BGLib.DotnetExtension.CommandLine", "CommandLineParseException", feature = "BGLib+DotnetExtension+CommandLine+CommandLineParseException")]
    class CommandLineParseException: crate::System::Exception {
        methods {
            ctor fn New(hint: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>);
            inst fn _ctor(hint: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
        }
    }
}
