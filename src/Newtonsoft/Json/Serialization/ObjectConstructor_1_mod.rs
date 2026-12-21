use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+ObjectConstructor_1")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "ObjectConstructor`1", feature = "Newtonsoft+Json+Serialization+ObjectConstructor_1")]
    class ObjectConstructor_1<T>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<__il::Il2CppObject>;
            virtual(13) fn Invoke(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
