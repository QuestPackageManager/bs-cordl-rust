use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGNet+Logging+ConsoleLogger")]
cordl_type! {
    #[il2cpp("BGNet.Logging", "ConsoleLogger", feature = "BGNet+Logging+ConsoleLogger")]
    class ConsoleLogger: __il::Il2CppObject {
        implements {
            crate::BGNet::Logging::Debug_ILogger,
        }
        methods {
            inst fn LogError(message: __il::Gc<__il::Il2CppString>);
            inst fn LogException(exception: __il::Gc<crate::System::Exception>, message: __il::Gc<__il::Il2CppString>);
            inst fn LogInfo(message: __il::Gc<__il::Il2CppString>);
            inst fn LogWarning(message: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
