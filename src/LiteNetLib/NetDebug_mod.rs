use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+NetDebug")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NetDebug", feature = "LiteNetLib+NetDebug")]
    class NetDebug: __il::Il2CppObject {
        methods {
            static fn WriteError(str: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            static fn WriteForce_Il2CppString_Il2CppArray0(str: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "WriteForce";
            static fn WriteForce_NetLogLevel_Il2CppString_Il2CppArray1(level: crate::LiteNetLib::NetLogLevel, str: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "WriteForce";
            static fn WriteLogic(logLevel: crate::LiteNetLib::NetLogLevel, str: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            static fn Write_Il2CppString_Il2CppArray0(str: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "Write";
            static fn Write_NetLogLevel_Il2CppString_Il2CppArray1(level: crate::LiteNetLib::NetLogLevel, str: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "Write";
        }
    }
}
