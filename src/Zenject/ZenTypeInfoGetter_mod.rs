use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ZenTypeInfoGetter")]
cordl_type! {
    #[il2cpp("Zenject", "ZenTypeInfoGetter", feature = "Zenject+ZenTypeInfoGetter")]
    class ZenTypeInfoGetter: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            virtual(13) fn Invoke() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
