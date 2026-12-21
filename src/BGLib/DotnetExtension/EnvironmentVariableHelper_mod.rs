use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+DotnetExtension+EnvironmentVariableHelper")]
cordl_type! {
    #[il2cpp("BGLib.DotnetExtension", "EnvironmentVariableHelper", feature = "BGLib+DotnetExtension+EnvironmentVariableHelper")]
    class EnvironmentVariableHelper: __il::Il2CppObject {
        methods {
            static fn GetDirectoryPath(variableName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn SetDirectoryPath(variableName: __il::Gc<__il::Il2CppString>, path: __il::Gc<__il::Il2CppString>);
        }
    }
}
