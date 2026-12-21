use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+ExtensionDataSetter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "ExtensionDataSetter", feature = "Newtonsoft+Json+Serialization+ExtensionDataSetter")]
    class ExtensionDataSetter: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(o: __il::Gc<__il::Il2CppObject>, key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(o: __il::Gc<__il::Il2CppObject>, key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
