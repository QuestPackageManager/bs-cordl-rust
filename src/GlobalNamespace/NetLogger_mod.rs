use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NetLogger")]
cordl_type! {
    #[il2cpp("", "NetLogger", feature = "NetLogger")]
    class NetLogger: __il::Il2CppObject {
        implements {
            crate::LiteNetLib::INetLogger,
        }
        methods {
            ctor fn New();
            inst fn WriteNet(level: crate::LiteNetLib::NetLogLevel, str: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
