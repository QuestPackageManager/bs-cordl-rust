use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+Creator_1")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "Creator`1", feature = "Newtonsoft+Json+Utilities+Creator_1")]
    class Creator_1<T>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> T;
            virtual(13) fn Invoke() -> T;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
