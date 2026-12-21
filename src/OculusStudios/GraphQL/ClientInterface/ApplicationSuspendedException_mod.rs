use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+ClientInterface+ApplicationSuspendedException")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.ClientInterface", "ApplicationSuspendedException", feature = "OculusStudios+GraphQL+ClientInterface+ApplicationSuspendedException")]
    class ApplicationSuspendedException: crate::System::Exception {
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, inner: __il::Gc<crate::System::Exception>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, inner: __il::Gc<crate::System::Exception>) = ".ctor";
        }
    }
}
