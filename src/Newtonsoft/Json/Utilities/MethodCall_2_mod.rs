use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+MethodCall_2")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "MethodCall`2", feature = "Newtonsoft+Json+Utilities+MethodCall_2")]
    class MethodCall_2<T, TResult>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(target: T, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> TResult;
            virtual(13) fn Invoke(target: T, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> TResult;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
