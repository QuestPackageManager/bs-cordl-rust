use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+INetLogger")]
cordl_type! {
    #[il2cpp("LiteNetLib", "INetLogger", feature = "LiteNetLib+INetLogger")]
    interface INetLogger, contract = INetLogger_Methods {
        methods {
            virtual(0) fn WriteNet(level: crate::LiteNetLib::NetLogLevel, str: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
        }
    }
}
