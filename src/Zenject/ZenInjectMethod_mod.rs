use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ZenInjectMethod")]
cordl_type! {
    #[il2cpp("Zenject", "ZenInjectMethod", feature = "Zenject+ZenInjectMethod")]
    class ZenInjectMethod: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(obj: __il::Gc<__il::Il2CppObject>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(obj: __il::Gc<__il::Il2CppObject>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
