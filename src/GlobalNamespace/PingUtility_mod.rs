use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PingUtility")]
cordl_type! {
    #[il2cpp("", "PingUtility", feature = "PingUtility")]
    class PingUtility: __il::Il2CppObject {
        methods {
            static fn PingAsync(url: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i64>>;
        }
    }
}
