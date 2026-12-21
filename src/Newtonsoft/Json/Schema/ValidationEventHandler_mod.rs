use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Schema+ValidationEventHandler")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Schema", "ValidationEventHandler", feature = "Newtonsoft+Json+Schema+ValidationEventHandler")]
    class ValidationEventHandler: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::Newtonsoft::Json::Schema::ValidationEventArgs>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::Newtonsoft::Json::Schema::ValidationEventArgs>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
