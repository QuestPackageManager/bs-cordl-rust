use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+ISynchronizeInvoke")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ISynchronizeInvoke", feature = "System+ComponentModel+ISynchronizeInvoke")]
    interface ISynchronizeInvoke, contract = ISynchronizeInvoke_Methods {
        methods {
            virtual(1) fn BeginInvoke(method: __il::Gc<crate::System::Delegate>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(0) fn get_InvokeRequired() -> bool;
        }
    }
}
