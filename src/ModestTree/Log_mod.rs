use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ModestTree+Log")]
cordl_type! {
    #[il2cpp("ModestTree", "Log", feature = "ModestTree+Log")]
    class Log: __il::Il2CppObject {
        methods {
            static fn Debug(message: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            static fn Error(message: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            static fn ErrorException_Exception0(e: __il::Gc<crate::System::Exception>) = "ErrorException";
            static fn ErrorException_Il2CppString_Exception1(message: __il::Gc<__il::Il2CppString>, e: __il::Gc<crate::System::Exception>) = "ErrorException";
            static fn Info(message: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            static fn Trace(message: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            static fn Warn(message: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
        }
    }
}
