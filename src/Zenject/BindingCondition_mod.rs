use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+BindingCondition")]
cordl_type! {
    #[il2cpp("Zenject", "BindingCondition", feature = "Zenject+BindingCondition")]
    class BindingCondition: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(c: __il::Gc<crate::Zenject::InjectContext>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(c: __il::Gc<crate::Zenject::InjectContext>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
