use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+DotnetExtension+ExternalProcessHelper")]
cordl_type! {
    #[il2cpp("BGLib.DotnetExtension", "ExternalProcessHelper", feature = "BGLib+DotnetExtension+ExternalProcessHelper")]
    class ExternalProcessHelper: __il::Il2CppObject {
        methods {
            static fn GetProcessOutputLines(path: __il::Gc<__il::Il2CppString>, arguments: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            static fn StartBackgroundProcess(path: __il::Gc<__il::Il2CppString>, arguments: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Diagnostics::Process>;
        }
    }
}
